use player_domain::Track;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct MopidyTrack {
    #[serde(default)]
    pub uri: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub artists: Vec<MopidyArtist>,
    pub album: Option<MopidyAlbum>,
    pub length: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MopidyArtist {
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MopidyAlbum {
    #[serde(default)]
    pub name: String,
    pub images: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MopidyTlTrack {
    pub track: MopidyTrack,
}

impl From<MopidyTrack> for Track {
    fn from(value: MopidyTrack) -> Self {
        let artwork_uri = value
            .album
            .as_ref()
            .and_then(|album| album.images.as_ref())
            .and_then(|images| images.first())
            .cloned();

        Self {
            uri: value.uri,
            title: value.name,
            artists: value
                .artists
                .into_iter()
                .map(|artist| artist.name)
                .collect(),
            album: value.album.map(|album| album.name),
            artwork_uri,
            duration_ms: value.length,
        }
    }
}
