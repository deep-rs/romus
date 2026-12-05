use serde::{Deserialize, Deserializer, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct OnlineArtist {
    pub id: i64,
    #[serde(default, deserialize_with = "nullable_name")]
    pub name: String,
    #[serde(default, rename = "picUrl")]
    pub cover_url: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct OnlineAlbum {
    pub id: i64,
    #[serde(default, deserialize_with = "nullable_name")]
    pub name: String,
    #[serde(default, rename = "picUrl")]
    pub cover_url: Option<String>,
    #[serde(default)]
    pub artists: Vec<OnlineArtist>,
    /// Album release time in Unix milliseconds. NetEase sends this on song
    /// detail rows but not on playlist-embedded rows.
    #[serde(
        default,
        rename = "publishTime",
        deserialize_with = "lenient_optional_i64"
    )]
    pub publish_time: Option<i64>,
    /// Coarse style tags. NetEase leaves this empty for most albums, but some
    /// catalogue entries carry a comma-separated list.
    #[serde(default, deserialize_with = "lenient_tags")]
    pub tags: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct OnlineSong {
    pub id: i64,
    #[serde(default, deserialize_with = "nullable_name")]
    pub name: String,
    #[serde(default, rename = "ar", alias = "artists")]
    pub artists: Vec<OnlineArtist>,
    #[serde(default, rename = "al", alias = "album")]
    pub album: OnlineAlbum,
    #[serde(default, rename = "dt", alias = "duration")]
    pub duration_ms: u64,
    #[serde(default)]
    pub fee: i32,
    /// Song release time in Unix milliseconds, present on song-detail and
    /// playlist rows.
    #[serde(
        default,
        rename = "publishTime",
        deserialize_with = "lenient_optional_i64"
    )]
    pub publish_time: Option<i64>,
}

impl OnlineSong {
    pub fn artist_names(&self) -> String {
        let names = self
            .artists
            .iter()
            .map(|artist| artist.name.trim())
            .filter(|name| !name.is_empty())
            .collect::<Vec<_>>();
        if names.is_empty() {
            "Unknown Artist".to_owned()
        } else {
            names.join(" / ")
        }
    }

    pub fn album_name(&self) -> Option<&str> {
        Some(self.album.name.as_str()).filter(|name| !name.trim().is_empty())
    }

    pub fn cover_url(&self) -> Option<&str> {
        self.album.cover_url.as_deref()
    }

    pub fn duration_millis(&self) -> Option<i64> {
        (self.duration_ms > 0).then(|| i64::try_from(self.duration_ms).unwrap_or(i64::MAX))
    }

    /// Release year derived from the song or album `publishTime`.
    pub fn release_year(&self) -> Option<i64> {
        let timestamp = self
            .publish_time
            .filter(|value| *value > 0)
            .or(self.album.publish_time.filter(|value| *value > 0))?;
        Some(year_from_unix_millis(timestamp))
    }

    /// NetEase only exposes style tags on the album, and only for some
    /// records. Treat an empty value as unknown rather than as a genre.
    pub fn genre(&self) -> Option<String> {
        self.album
            .tags
            .as_deref()
            .map(str::trim)
            .filter(|tags| !tags.is_empty())
            .map(str::to_owned)
    }
}

/// Calendar year for a Unix timestamp in milliseconds.
fn year_from_unix_millis(timestamp: i64) -> i64 {
    // Howard Hinnant's `civil_from_days`, restricted to the year part.
    let days = timestamp.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let month_index = (5 * doy + 2) / 153;
    // `month_index` 10 and 11 are January and February, which belong to the
    // next calendar year in this March-based epoch.
    if month_index >= 10 { year + 1 } else { year }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct OnlineCreator {
    #[serde(default, rename = "userId")]
    pub id: i64,
    #[serde(default, deserialize_with = "nullable_name")]
    pub nickname: String,
    #[serde(default, rename = "avatarUrl")]
    pub avatar_url: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct OnlinePlaylist {
    pub id: i64,
    #[serde(default, deserialize_with = "nullable_name")]
    pub name: String,
    #[serde(default, rename = "coverImgUrl", alias = "picUrl")]
    pub cover_url: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, rename = "trackCount", deserialize_with = "lenient_u64")]
    pub track_count: u64,
    #[serde(default, rename = "playCount", deserialize_with = "lenient_u64")]
    pub play_count: u64,
    #[serde(default, deserialize_with = "nullable_creator")]
    pub creator: OnlineCreator,
    /// Present on `/api/user/playlist` rows and on detail responses.
    #[serde(default, deserialize_with = "nullable_bool")]
    pub subscribed: bool,
    #[serde(default, rename = "userId")]
    pub user_id: i64,
    /// Song objects returned inline by the playlist detail endpoint. Square
    /// rows send `null` here, so accept both shapes.
    #[serde(
        default,
        deserialize_with = "nullable_vec",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub tracks: Vec<OnlineSong>,
}

impl OnlinePlaylist {
    pub fn creator_name(&self) -> &str {
        self.creator.nickname.as_str()
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct OnlineAccount {
    #[serde(rename = "userId")]
    pub id: i64,
    #[serde(default, deserialize_with = "nullable_name")]
    pub nickname: String,
    #[serde(default, rename = "avatarUrl")]
    pub avatar_url: Option<String>,
    /// NetEase returns 0 for a regular account and a non-zero value for members.
    #[serde(default, rename = "vipType")]
    pub vip_type: Option<i64>,
}

impl OnlineAccount {
    pub fn initial(&self) -> String {
        self.nickname
            .chars()
            .next()
            .unwrap_or('N')
            .to_uppercase()
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Standard,
    Higher,
    #[default]
    Exhigh,
    Lossless,
    Hires,
}

impl Quality {
    pub const fn level(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Higher => "higher",
            Self::Exhigh => "exhigh",
            Self::Lossless => "lossless",
            Self::Hires => "hires",
        }
    }

    pub const fn bitrate(self) -> u32 {
        match self {
            Self::Standard => 128_000,
            Self::Higher => 192_000,
            Self::Exhigh => 320_000,
            Self::Lossless => 350_000,
            Self::Hires => 999_000,
        }
    }

    pub fn from_level(level: &str) -> Self {
        match level {
            "standard" => Self::Standard,
            "higher" => Self::Higher,
            "lossless" => Self::Lossless,
            "hires" => Self::Hires,
            _ => Self::Exhigh,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SearchSongs {
    #[serde(default)]
    pub songs: Vec<OnlineSong>,
    #[serde(default, rename = "songCount")]
    pub total: u64,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct SearchPlaylists {
    #[serde(default)]
    pub playlists: Vec<OnlinePlaylist>,
    #[serde(default, rename = "playlistCount")]
    pub total: u64,
}

/// Transient CDN ticket. Never persisted: the URL expires quickly.
#[derive(Clone)]
pub struct StreamTicket {
    pub song_id: i64,
    pub url: String,
    pub format: String,
    pub expires_after_seconds: u64,
    pub trial: bool,
    pub size: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrStatus {
    Expired,
    Waiting,
    Confirming,
    Authorized,
}

fn nullable_name<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Option::<String>::deserialize(deserializer).map(Option::unwrap_or_default)
}

/// NetEase mixes integers and floats for counters (`playCount` arrives as
/// `80319.0` on personalized rows but as an integer elsewhere).
fn lenient_u64<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value {
        serde_json::Value::Number(number) => number
            .as_u64()
            .or_else(|| number.as_f64().map(|value| value.max(0.0) as u64))
            .unwrap_or(0),
        serde_json::Value::String(text) => text.trim().parse().unwrap_or(0),
        _ => 0,
    })
}

/// NetEase occasionally sends timestamps as numbers and strings, and sends
/// `0`/`null` when an item has no publish time.
fn lenient_optional_i64<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<i64>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    let parsed = match value {
        serde_json::Value::Number(number) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|value| value as i64))
            .filter(|value| *value > 0),
        serde_json::Value::String(text) => {
            text.trim().parse::<i64>().ok().filter(|value| *value > 0)
        }
        _ => None,
    };
    Ok(parsed)
}

/// Album style tags are usually a comma-separated string, but square-bracket
/// rows can send an array. Normalize both to a single display string.
fn lenient_tags<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    let tags = match value {
        serde_json::Value::String(text) => text
            .split([',', '，', '/', '|'])
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .collect::<Vec<_>>()
            .join(" / "),
        serde_json::Value::Array(items) => items
            .iter()
            .filter_map(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .collect::<Vec<_>>()
            .join(" / "),
        _ => String::new(),
    };
    Ok((!tags.is_empty()).then_some(tags))
}

fn nullable_creator<'de, D: Deserializer<'de>>(deserializer: D) -> Result<OnlineCreator, D::Error> {
    Option::<OnlineCreator>::deserialize(deserializer).map(Option::unwrap_or_default)
}

fn nullable_bool<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    Ok(Option::<bool>::deserialize(deserializer)?.unwrap_or_default())
}

fn nullable_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn personalized_playlist_accepts_float_counters() {
        let playlist: OnlinePlaylist = serde_json::from_value(json!({
            "id": 14059525576i64,
            "name": "游戏超燃BGM",
            "trackCount": 20,
            "playCount": 80319.0,
        }))
        .expect("personalized playlist");
        assert_eq!(playlist.play_count, 80319);
        assert_eq!(playlist.track_count, 20);
    }

    #[test]
    fn chart_playlist_accepts_null_creator_and_subscribe_state() {
        let playlist: OnlinePlaylist = serde_json::from_value(json!({
            "id": 19723756i64,
            "name": "飙升榜",
            "creator": null,
            "subscribed": null,
        }))
        .expect("chart playlist");
        assert!(!playlist.subscribed);
        assert_eq!(playlist.creator_name(), "");
    }

    #[test]
    fn playlist_square_accepts_null_tracks() {
        let playlist: OnlinePlaylist = serde_json::from_value(json!({
            "id": 8668604222i64,
            "name": "听·颜人中热门精选|晚安",
            "playCount": null,
            "tracks": null,
        }))
        .expect("square playlist");
        assert!(playlist.tracks.is_empty());
        assert_eq!(playlist.play_count, 0);
    }

    #[test]
    fn song_release_year_uses_publish_time() {
        let song: OnlineSong = serde_json::from_value(json!({
            "id": 2643601091i64,
            "name": "土坡上的狗尾巴草",
            "publishTime": 1730736000000i64,
            "al": { "id": 252860614, "name": "土坡上的狗尾巴草" },
        }))
        .expect("song");
        assert_eq!(song.release_year(), Some(2024));
    }

    #[test]
    fn song_release_year_falls_back_to_album_publish_time() {
        let song: OnlineSong = serde_json::from_value(json!({
            "id": 1i64,
            "name": "Track",
            "publishTime": 0,
            "al": { "id": 2, "name": "Album", "publishTime": "1059580800000" },
        }))
        .expect("song");
        assert_eq!(song.release_year(), Some(2003));
    }

    #[test]
    fn song_without_publish_time_has_no_year() {
        let song: OnlineSong = serde_json::from_value(json!({
            "id": 1i64,
            "name": "Track",
            "al": { "id": 2, "name": "Album" },
        }))
        .expect("song");
        assert_eq!(song.release_year(), None);
    }

    #[test]
    fn empty_album_tags_mean_unknown_genre() {
        let song: OnlineSong = serde_json::from_value(json!({
            "id": 1i64,
            "name": "Track",
            "al": { "id": 2, "name": "Album", "tags": "" },
        }))
        .expect("song");
        assert_eq!(song.genre(), None);
    }

    #[test]
    fn album_tags_are_normalized() {
        let song: OnlineSong = serde_json::from_value(json!({
            "id": 1i64,
            "name": "Track",
            "al": { "id": 2, "name": "Album", "tags": ["流行", "摇滚", ""] },
        }))
        .expect("song");
        assert_eq!(song.genre().as_deref(), Some("流行 / 摇滚"));
    }
}
