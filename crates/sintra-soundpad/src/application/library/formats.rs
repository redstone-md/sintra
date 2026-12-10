//! The audio files a soundpad holds.

/// Audio files the soundpad plays, by extension, with their MIME type.
pub const FORMATS: [(&str, &str); 7] = [
    ("mp3", "audio/mpeg"),
    ("ogg", "audio/ogg"),
    ("oga", "audio/ogg"),
    ("opus", "audio/ogg"),
    ("wav", "audio/wav"),
    ("flac", "audio/flac"),
    ("m4a", "audio/mp4"),
];
/// The supported extension of `file`, lowercase.
pub fn ext_of(file: &str) -> Option<&'static str> {
    let ext = file.rsplit_once('.')?.1.to_ascii_lowercase();
    FORMATS
        .iter()
        .find(|(known, _)| *known == ext)
        .map(|(e, _)| *e)
}

/// The MIME type of `file`, for a browser.
pub fn mime(file: &str) -> &'static str {
    ext_of(file)
        .and_then(|ext| FORMATS.iter().find(|(e, _)| *e == ext))
        .map_or("application/octet-stream", |(_, mime)| *mime)
}
