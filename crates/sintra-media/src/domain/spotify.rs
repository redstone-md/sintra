//! Spotify links played from other catalogues: a link is read for the artist
//! and title, which are then searched on SoundCloud or YouTube. Spotify audio
//! itself is never streamed by this path.

use async_trait::async_trait;
use sintra_shared::DomainError;

/// Reads what a Spotify link names, without a Spotify account.
#[async_trait]
pub trait SpotifyReader: Send + Sync {
    /// The catalogue search for `link`, such as "Rick Astley - Never Gonna
    /// Give You Up". Fails when Spotify does not know the link.
    async fn search_text(&self, link: &SpotifyLink) -> Result<String, DomainError>;
}

/// What a Spotify link points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpotifyKind {
    /// One song.
    Track,
    /// An album: its best match, often a full-album upload, is played.
    Album,
    /// An artist: a search for the name plays one of their songs.
    Artist,
    /// A playlist, episode or show: their tracks are not listed without
    /// Spotify's API, so they are not supported.
    Other,
}

/// A parsed `open.spotify.com` or `spotify:` link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpotifyLink {
    /// What it points at.
    pub kind: SpotifyKind,
    /// The base-62 id.
    pub id: String,
}

impl SpotifyLink {
    /// Parses `https://open.spotify.com/[intl-xx/]<kind>/<id>[?...]` and
    /// `spotify:<kind>:<id>`; `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let (kind, id) = if let Some(uri) = text.strip_prefix("spotify:") {
            uri.split_once(':')?
        } else {
            let rest = text
                .strip_prefix("https://")
                .or_else(|| text.strip_prefix("http://"))?
                .strip_prefix("open.spotify.com/")?;
            let rest = rest.split(['?', '#']).next()?;
            let mut parts = rest.split('/').filter(|p| !p.is_empty());
            let mut kind = parts.next()?;
            if kind.starts_with("intl-") {
                kind = parts.next()?;
            }
            (kind, parts.next()?)
        };
        let valid =
            !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_alphanumeric());
        valid.then(|| Self {
            kind: match kind {
                "track" => SpotifyKind::Track,
                "album" => SpotifyKind::Album,
                "artist" => SpotifyKind::Artist,
                _ => SpotifyKind::Other,
            },
            id: id.to_owned(),
        })
    }

    /// The canonical page URL, which carries the metadata read for a search.
    pub fn page_url(&self) -> String {
        let kind = match self.kind {
            SpotifyKind::Track => "track",
            SpotifyKind::Album => "album",
            SpotifyKind::Artist => "artist",
            SpotifyKind::Other => "playlist",
        };
        format!("https://open.spotify.com/{kind}/{}", self.id)
    }
}

/// What the page or oEmbed told about the link.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpotifyMeta {
    /// `og:title`, or oEmbed's `title`.
    pub title: Option<String>,
    /// `og:description`: "Artist · Album · Song · 1987" for a track,
    /// "Artist · Album · 1973 · 10 songs" for an album.
    pub description: Option<String>,
}

/// Separator of `og:description` fields.
const FIELD: &str = " · ";
/// Wording Spotify wraps album titles in.
const ALBUM_PREFIX: &str = "Listen to ";
const ALBUM_INFIX: &str = " - Album by ";

impl SpotifyMeta {
    /// The search text for a link of `kind`: "Artist - Title" for a track,
    /// "Artist - Album" for an album, the name for an artist. `None` when
    /// the metadata is missing or the kind is not supported.
    pub fn search_text(&self, kind: SpotifyKind) -> Option<String> {
        let title = self
            .title
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())?;
        let artist = self
            .description
            .as_deref()
            .and_then(|d| d.split(FIELD).next())
            .map(str::trim)
            .filter(|a| !a.is_empty() && *a != "Artist");
        match kind {
            SpotifyKind::Track => Some(match artist {
                Some(artist) => format!("{artist} - {title}"),
                None => title.to_owned(),
            }),
            SpotifyKind::Album => {
                let album = title.strip_prefix(ALBUM_PREFIX).unwrap_or(title);
                let album = album.split(ALBUM_INFIX).next().unwrap_or(album);
                Some(match artist {
                    Some(artist) => format!("{artist} - {album}"),
                    None => album.to_owned(),
                })
            }
            SpotifyKind::Artist => Some(title.to_owned()),
            SpotifyKind::Other => None,
        }
    }

    /// Reads `og:title` and `og:description` from a page. Spotify writes
    /// each `<meta property=".." content="..">` on its own, attributes in
    /// that order.
    pub fn from_page(html: &str) -> Self {
        Self {
            title: meta(html, "og:title"),
            description: meta(html, "og:description"),
        }
    }
}

/// The decoded `content` of `<meta property="{property}" content="...">`.
fn meta(html: &str, property: &str) -> Option<String> {
    let marker = format!("property=\"{property}\"");
    let at = html.find(&marker)? + marker.len();
    let tag_end = html[at..].find('>')? + at;
    let tag = &html[at..tag_end];
    let value = tag.split_once("content=\"")?.1.split('"').next()?;
    Some(html_escape::decode_html_entities(value).into_owned())
}

#[cfg(test)]
mod tests {
    use super::{SpotifyKind, SpotifyLink, SpotifyMeta};

    #[test]
    fn links_and_uris_parse() {
        let link = SpotifyLink::parse(
            "https://open.spotify.com/intl-de/track/4uLU6hMCjMI75M1A2tKUQC?si=ab",
        )
        .unwrap();
        assert_eq!(link.kind, SpotifyKind::Track);
        assert_eq!(link.id, "4uLU6hMCjMI75M1A2tKUQC");
        assert_eq!(
            link.page_url(),
            "https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC"
        );
        assert_eq!(
            SpotifyLink::parse("spotify:album:4LH4d3cOWNNsVw41Gqt2kv").map(|l| l.kind),
            Some(SpotifyKind::Album)
        );
        assert_eq!(SpotifyLink::parse("https://youtu.be/x"), None);
        assert_eq!(
            SpotifyLink::parse("https://open.spotify.com/track/a--b"),
            None
        );
    }

    #[test]
    fn page_metadata_becomes_a_search() {
        let page = r#"<head><meta property="og:title" content="Never Gonna Give You Up"/>
            <meta property="og:description" content="Rick Astley &amp; Co · Whenever You Need Somebody · Song · 1987"/>"#;
        let meta = SpotifyMeta::from_page(page);
        assert_eq!(
            meta.search_text(SpotifyKind::Track).as_deref(),
            Some("Rick Astley & Co - Never Gonna Give You Up")
        );
        let album = SpotifyMeta {
            title: Some(
                "Listen to The Dark Side of the Moon - Album by Pink Floyd | Spotify".into(),
            ),
            description: Some("Pink Floyd · Album · 1973 · 10 songs".into()),
        };
        assert_eq!(
            album.search_text(SpotifyKind::Album).as_deref(),
            Some("Pink Floyd - The Dark Side of the Moon")
        );
        assert_eq!(album.search_text(SpotifyKind::Other), None);
        assert_eq!(SpotifyMeta::default().search_text(SpotifyKind::Track), None);
    }
}
