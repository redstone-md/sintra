//! Mono Opus in an Ogg stream (RFC 7845), written frame by frame.
//!
//! A page is closed every second so a crash leaves a file that plays up to
//! its last second; the reader below finds how far such a file goes.

use crate::domain::pcm::{FRAME, SAMPLE_RATE};
use ogg::{PacketReader, PacketWriteEndInfo, PacketWriter};
use opus2::{Application, Bitrate, Channels, Encoder};
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::Path;

/// Packets per Ogg page: one second of 20 ms frames.
const PACKETS_PER_PAGE: u32 = 50;
/// Largest Opus packet asked of the encoder.
const MAX_PACKET: usize = 1500;
/// Silent frames the encoder sees before its silent packet is reused: by
/// then it has settled, and repeating that packet decodes as silence
/// without spending encoder time on long quiet stretches.
const SETTLE_FRAMES: u32 = 10;

/// Writes one Ogg Opus file.
pub struct OggOpusWriter {
    packets: PacketWriter<'static, BufWriter<File>>,
    encoder: Encoder,
    serial: u32,
    /// Samples in the packets encoded so far, pre-skip included.
    encoded: u64,
    in_page: u32,
    zero_run: u32,
    silence: Option<Vec<u8>>,
    /// The newest packet, held back so the last one can end the stream.
    held: Option<(Vec<u8>, u64)>,
}

impl OggOpusWriter {
    /// Creates `path` and writes the Opus headers.
    pub fn create(path: &Path, bitrate: i32, serial: u32) -> std::io::Result<Self> {
        let mut encoder = Encoder::new(SAMPLE_RATE, Channels::Mono, Application::Audio)
            .map_err(std::io::Error::other)?;
        encoder
            .set_bitrate(Bitrate::Bits(bitrate))
            .map_err(std::io::Error::other)?;
        let pre_skip = encoder.get_lookahead().map_err(std::io::Error::other)?;
        let mut packets = PacketWriter::new(BufWriter::new(File::create(path)?));
        packets.write_packet(
            head(u16::try_from(pre_skip).unwrap_or(0)),
            serial,
            PacketWriteEndInfo::EndPage,
            0,
        )?;
        packets.write_packet(tags(), serial, PacketWriteEndInfo::EndPage, 0)?;
        packets.inner_mut().flush()?;
        Ok(Self {
            packets,
            encoder,
            serial,
            encoded: 0,
            in_page: 0,
            zero_run: 0,
            silence: None,
            held: None,
        })
    }

    /// Encodes one 20 ms frame.
    pub fn write(&mut self, frame: &[f32; FRAME]) -> std::io::Result<()> {
        let silent = frame.iter().all(|s| *s == 0.0);
        self.zero_run = if silent { self.zero_run + 1 } else { 0 };
        let packet = match &self.silence {
            Some(packet) if self.zero_run > SETTLE_FRAMES => packet.clone(),
            _ => {
                let packet = self.encode(frame)?;
                if self.zero_run == SETTLE_FRAMES {
                    self.silence = Some(packet.clone());
                }
                packet
            }
        };
        self.encoded += FRAME as u64;
        if let Some((previous, granule)) = self.held.replace((packet, self.encoded)) {
            self.in_page += 1;
            let end = if self.in_page >= PACKETS_PER_PAGE {
                self.in_page = 0;
                PacketWriteEndInfo::EndPage
            } else {
                PacketWriteEndInfo::NormalPacket
            };
            self.packets
                .write_packet(previous, self.serial, end, granule)?;
            if end == PacketWriteEndInfo::EndPage {
                self.packets.inner_mut().flush()?;
            }
        }
        Ok(())
    }

    /// Ends the stream and closes the file.
    pub fn finish(mut self) -> std::io::Result<()> {
        if self.held.is_none() {
            self.write(&[0.0; FRAME])?;
        }
        if let Some((packet, granule)) = self.held.take() {
            self.packets.write_packet(
                packet,
                self.serial,
                PacketWriteEndInfo::EndStream,
                granule,
            )?;
        }
        let mut file = self.packets.into_inner();
        file.flush()?;
        file.get_ref().sync_data()
    }

    fn encode(&mut self, frame: &[f32; FRAME]) -> std::io::Result<Vec<u8>> {
        self.encoder
            .encode_vec_float(frame, MAX_PACKET)
            .map_err(std::io::Error::other)
    }
}

/// The identification header.
fn head(pre_skip: u16) -> Vec<u8> {
    let mut head = b"OpusHead".to_vec();
    head.push(1);
    head.push(1);
    head.extend_from_slice(&pre_skip.to_le_bytes());
    head.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    head.extend_from_slice(&0i16.to_le_bytes());
    head.push(0);
    head
}

/// The comment header: the vendor and no comments.
fn tags() -> Vec<u8> {
    const VENDOR: &[u8] = b"sintra";
    let mut tags = b"OpusTags".to_vec();
    tags.extend_from_slice(&(VENDOR.len() as u32).to_le_bytes());
    tags.extend_from_slice(VENDOR);
    tags.extend_from_slice(&0u32.to_le_bytes());
    tags
}

/// Samples of audio in a file, read from its last complete page: what a
/// file cut short by a crash still plays. 0 when nothing is readable.
pub fn playable_samples(path: &Path) -> u64 {
    let Ok(file) = File::open(path) else {
        return 0;
    };
    let mut reader = PacketReader::new(BufReader::new(file));
    let (mut pre_skip, mut granule) = (0u64, 0u64);
    // A torn last page ends the loop with an error; what came before counts.
    while let Ok(Some(packet)) = reader.read_packet() {
        if packet.data.starts_with(b"OpusHead") && packet.data.len() >= 12 {
            pre_skip = u64::from(u16::from_le_bytes([packet.data[10], packet.data[11]]));
        } else if packet.last_in_page() {
            granule = granule.max(packet.absgp_page());
        }
    }
    granule.saturating_sub(pre_skip)
}
