use common_lib::json::{JsonVal, escape_string, parse};

pub struct Music {
    pub id: String,
    pub title: String,
    pub artist_id: String,
    pub album_id: String,
}

impl Music {
    const MUSICS_FIELD: &str = "musics";
    const ID_FIELD: &str = "id";
    const TITLE_FIELD: &str = "title";
    const ARTIST_ID_FIELD: &str = "artist_id";
    const ALBUM_ID_FIELD: &str = "album_id";
    pub fn new() -> Self {
        Music {
            id: String::from("0"),
            title: String::from(""),
            artist_id: String::from(""),
            album_id: String::from("0"),
        }
    }

    pub fn copy(music: &Music) -> Self {
        Music {
            id: music.id.clone(),
            title: music.title.clone(),
            artist_id: music.artist_id.clone(),
            album_id: music.album_id.clone(),
        }
    }

    pub fn encode_musics_as_json(musics: &[Music]) -> String {
        let mut json = String::from("{\n");
        json += &format!("\"{}\": [\n", Music::MUSICS_FIELD);

        for (i, music) in musics.iter().enumerate() {
            json += "{\n";
            json += &format!("\"{}\":\"{}\",\n", Music::ID_FIELD, music.id);
            json += &format!(
                "\"{}\":\"{}\",\n",
                Music::TITLE_FIELD,
                escape_string(&music.title)
            );
            json += &format!("\"{}\":\"{}\",\n", Music::ARTIST_ID_FIELD, &music.artist_id);
            json += &format!("\"{}\":\"{}\"\n", Music::ALBUM_ID_FIELD, music.album_id);

            if i < musics.len() - 1 {
                json += "},\n";
            } else {
                json += "}\n";
            }
        }

        json += "]\n";
        json += "}\n";

        json
    }

    pub fn decode_musics_from_json(json: &str) -> Vec<Music> {
        let mut ret_musics = Vec::new();
        let root = parse(json).tree;
        if let JsonVal::Array(musics) = &root[Music::MUSICS_FIELD] {
            for music_val in musics {
                let mut music = Music::new();
                if let JsonVal::Object(music_obj) = music_val {
                    let music_tree = &music_obj.tree;

                    if let JsonVal::String(id) = &music_tree[Music::ID_FIELD] {
                        music.id = id.clone();
                    } else {
                        panic!("Failed to decode id.");
                    }

                    if let JsonVal::String(title) = &music_tree[Music::TITLE_FIELD] {
                        music.title = title.clone();
                    } else {
                        panic!("Failed to decode title.");
                    }

                    if let JsonVal::String(artist) = &music_tree[Music::ARTIST_ID_FIELD] {
                        music.artist_id = artist.clone();
                    } else {
                        panic!("Failed to decode artist.");
                    }

                    if let JsonVal::String(album_id) = &music_tree[Music::ALBUM_ID_FIELD] {
                        music.album_id = album_id.clone();
                    } else {
                        panic!("Failed to decode album_id.");
                    }
                }

                ret_musics.push(music);
            }
        }

        ret_musics
    }
}

impl Default for Music {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Album {
    pub id: String,
    pub title: String,
    pub artist_id: String,
    pub music_ids: Vec<String>,
}

impl Album {
    const ALBUMS_FIELD: &str = "albums";
    const ID_FIELD: &str = "id";
    const TITLE_FIELD: &str = "title";
    const ARTIST_ID_FIELD: &str = "artist_id";
    const MUSIC_IDS_FIELD: &str = "music_ids";

    pub fn new() -> Self {
        Album {
            id: String::from("0"),
            title: String::from(""),
            artist_id: String::from(""),
            music_ids: Vec::new(),
        }
    }

    pub fn copy(album: &Album) -> Self {
        Album {
            id: album.id.clone(),
            title: album.title.clone(),
            artist_id: album.artist_id.clone(),
            music_ids: album.music_ids.clone(),
        }
    }

    pub fn encode_albums_as_json(albums: &[Album]) -> String {
        let mut json = String::from("{\n");
        json += "\"albums\": [\n";

        for (i, album) in albums.iter().enumerate() {
            json += "{\n";
            json += &format!("\"{}\":\"{}\",\n", Album::ID_FIELD, album.id);
            json += &format!(
                "\"{}\":\"{}\",\n",
                Album::TITLE_FIELD,
                escape_string(&album.title)
            );
            json += &format!("\"{}\":\"{}\",\n", Album::ARTIST_ID_FIELD, album.artist_id);

            json += &format!("\"{}\":[\n", Album::MUSIC_IDS_FIELD);
            for (j, music) in album.music_ids.iter().enumerate() {
                if j < album.music_ids.len() - 1 {
                    json += &format!("\"{}\",\n", music);
                } else {
                    json += &format!("\"{}\"\n", music);
                }
            }
            json += "]\n";

            if i < albums.len() - 1 {
                json += "},\n";
            } else {
                json += "}\n";
            }
        }

        json += "]\n";
        json += "}\n";

        json
    }

    pub fn decode_albums_from_json(json: &str) -> Vec<Album> {
        let mut ret_albums = Vec::new();

        let root = parse(json).tree;
        if let JsonVal::Array(albums) = &root[Album::ALBUMS_FIELD] {
            for album_val in albums {
                let mut album = Album::new();
                if let JsonVal::Object(album_obj) = album_val {
                    let album_tree = &album_obj.tree;

                    if let JsonVal::String(id) = &album_tree[Album::ID_FIELD] {
                        album.id = id.clone();
                    } else {
                        panic!("Failed to decode {}", Album::ID_FIELD);
                    }

                    if let JsonVal::String(title) = &album_tree[Album::TITLE_FIELD] {
                        album.title = title.clone();
                    } else {
                        panic!("Failed to decode {}", Album::TITLE_FIELD);
                    }

                    if let JsonVal::String(artist) = &album_tree[Album::ARTIST_ID_FIELD] {
                        album.artist_id = artist.clone();
                    } else {
                        panic!("Failed to decode {}", Album::ARTIST_ID_FIELD);
                    }

                    if let JsonVal::Array(music_ids) = &album_tree[Album::MUSIC_IDS_FIELD] {
                        for music_id_val in music_ids {
                            if let JsonVal::String(music_id) = music_id_val {
                                album.music_ids.push(music_id.clone());
                            } else {
                                panic!("Failed to decode one of {}", Album::MUSIC_IDS_FIELD);
                            }
                        }
                    } else {
                        panic!("Failed to decode {}", Album::MUSIC_IDS_FIELD);
                    }
                }

                ret_albums.push(album);
            }
        }

        ret_albums
    }
}

impl Default for Album {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Artist {
    pub id: String,
    pub name: String,
    pub music_ids: Vec<String>,
}

impl Artist {
    const ARTISTS_FIELD: &str = "artists";
    const ID_FIELD: &str = "id";
    const NAME_FIELD: &str = "name";
    const MUSIC_IDS_FIELD: &str = "music_ids";

    pub fn new() -> Self {
        Artist {
            id: String::new(),
            name: String::new(),
            music_ids: Vec::new(),
        }
    }

    pub fn copy(artist: &Artist) -> Self {
        Artist {
            id: artist.id.clone(),
            name: artist.name.clone(),
            music_ids: artist.music_ids.clone(),
        }
    }

    pub fn encode_artists_as_json(artists: &[Artist]) -> String {
        let mut json = String::from("{\n");
        json += &format!("\"{}\": [\n", Artist::ARTISTS_FIELD);

        for (i, artist) in artists.iter().enumerate() {
            json += "{\n";
            json += &format!("\"{}\":\"{}\",\n", Artist::ID_FIELD, artist.id);
            json += &format!(
                "\"{}\":\"{}\",\n",
                Artist::NAME_FIELD,
                escape_string(&artist.name)
            );

            json += &format!("\"{}\":[\n", Artist::MUSIC_IDS_FIELD);
            for (j, music) in artist.music_ids.iter().enumerate() {
                if j < artist.music_ids.len() - 1 {
                    json += &format!("\"{}\",\n", music);
                } else {
                    json += &format!("\"{}\"\n", music);
                }
            }
            json += "]\n";

            if i < artists.len() - 1 {
                json += "},\n";
            } else {
                json += "}\n";
            }
        }

        json += "]\n";
        json += "}\n";

        json
    }

    pub fn decode_artists_from_json(json: &str) -> Vec<Artist> {
        let mut ret_artists = Vec::new();

        let root = parse(json).tree;

        if let JsonVal::Array(artists) = &root[Artist::ARTISTS_FIELD] {
            for artist_val in artists {
                let mut artist = Artist::new();
                if let JsonVal::Object(artist_obj) = artist_val {
                    let artist_root = &artist_obj.tree;

                    if let JsonVal::String(id) = &artist_root[Artist::ID_FIELD] {
                        artist.id = id.clone();
                    } else {
                        panic!("Failed to decode {}", Artist::ID_FIELD);
                    }

                    if let JsonVal::String(name) = &artist_root[Artist::NAME_FIELD] {
                        artist.name = name.clone();
                    } else {
                        panic!("Failed to decode {}", Artist::NAME_FIELD);
                    }

                    if let JsonVal::Array(music_ids) = &artist_root[Artist::MUSIC_IDS_FIELD] {
                        for music_id in music_ids {
                            if let JsonVal::String(id) = music_id {
                                artist.music_ids.push(id.clone());
                            } else {
                                panic!("Failed to decode one of {}", Artist::MUSIC_IDS_FIELD)
                            }
                        }
                    } else {
                        panic!("Failed to decode {}", Artist::MUSIC_IDS_FIELD);
                    }
                } else {
                    panic!("Failed to decode one of {}", Artist::ARTISTS_FIELD);
                }
                ret_artists.push(artist);
            }
        } else {
            panic!("Failed to decode {}", Artist::ARTISTS_FIELD);
        }

        ret_artists
    }
}

impl Default for Artist {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_and_decode_musics() {
        let mut musics = Vec::new();
        let mut music = Music::new();
        music.id = String::from("1");
        music.title = String::from("title1");
        music.artist_id = String::from("artist1");
        music.album_id = String::from("1");
        musics.push(music);

        let mut music = Music::new();
        music.id = String::from("2");
        music.title = String::from("title2");
        music.artist_id = String::from("artist2");
        music.album_id = String::from("2");
        musics.push(music);

        let mut music = Music::new();
        music.id = String::from("3");
        music.title = String::from("title3");
        music.artist_id = String::from("artist3");
        music.album_id = String::from("3");
        musics.push(music);

        let mut music = Music::new();
        music.id = String::from("4");
        music.title = String::from("\"title4\"");
        music.artist_id = String::from("artist4");
        music.album_id = String::from("4");
        musics.push(music);

        let json = Music::encode_musics_as_json(&musics);

        let decoded_musics = Music::decode_musics_from_json(&json);

        assert_eq!(decoded_musics.len(), musics.len());

        let len = musics.len();

        for i in 0..len {
            assert_eq!(decoded_musics[i].id, musics[i].id);
            assert_eq!(decoded_musics[i].title, musics[i].title);
            assert_eq!(decoded_musics[i].artist_id, musics[i].artist_id);
            assert_eq!(decoded_musics[i].album_id, musics[i].album_id);
        }
    }

    #[test]
    fn encode_and_decode_albums() {
        let mut albums = Vec::new();
        let mut album = Album::new();
        album.id = String::from("1");
        album.title = String::from("title1");
        album.artist_id = String::from("artist1");
        album.music_ids = vec![String::from("0"), String::from("1"), String::from("2")];
        albums.push(album);

        let mut album = Album::new();
        album.id = String::from("2");
        album.title = String::from("title2");
        album.artist_id = String::from("artist2");
        album.music_ids = vec![String::from("3"), String::from("4"), String::from("5")];
        albums.push(album);

        let mut album = Album::new();
        album.id = String::from("3");
        album.title = String::from("title3");
        album.artist_id = String::from("artist3");
        album.music_ids = vec![String::from("6"), String::from("7"), String::from("8")];
        albums.push(album);

        let mut album = Album::new();
        album.id = String::from("4");
        album.title = String::from("\"title4\"");
        album.artist_id = String::from("artist4");
        album.music_ids = vec![String::from("9")];
        albums.push(album);

        let json = Album::encode_albums_as_json(&albums);

        let decoded_albums = Album::decode_albums_from_json(&json);

        assert_eq!(decoded_albums.len(), albums.len());

        let len = albums.len();

        for i in 0..len {
            assert_eq!(decoded_albums[i].id, albums[i].id);
            assert_eq!(decoded_albums[i].title, albums[i].title);
            assert_eq!(decoded_albums[i].artist_id, albums[i].artist_id);

            assert_eq!(decoded_albums[i].music_ids.len(), albums[i].music_ids.len());

            let music_hashes_len = albums[i].music_ids.len();
            for j in 0..music_hashes_len {
                assert_eq!(decoded_albums[i].music_ids[j], albums[i].music_ids[j]);
            }
        }
    }

    #[test]
    fn encode_and_decode_artists() {
        let mut artists = Vec::new();
        let mut artist = Artist::new();
        artist.id = String::from("1");
        artist.name = String::from("a");
        artist.music_ids = vec![String::from("music1"), String::from("music2")];
        artists.push(artist);

        let mut artist = Artist::new();
        artist.id = String::from("2");
        artist.name = String::from("b");
        artist.music_ids = vec![String::from("music3")];
        artists.push(artist);

        let mut artist = Artist::new();
        artist.id = String::from("3");
        artist.name = String::from("\"c\"");
        artist.music_ids = vec![String::from("music4")];
        artists.push(artist);

        let json = Artist::encode_artists_as_json(&artists);

        let decoded_artists = Artist::decode_artists_from_json(&json);

        assert_eq!(decoded_artists.len(), artists.len());

        let len = artists.len();

        for i in 0..len {
            assert_eq!(decoded_artists[i].id, artists[i].id);
            assert_eq!(decoded_artists[i].name, artists[i].name);

            assert_eq!(
                decoded_artists[i].music_ids.len(),
                artists[i].music_ids.len()
            );

            let music_ids_len = artists[i].music_ids.len();
            for j in 0..music_ids_len {
                assert_eq!(decoded_artists[i].music_ids[j], artists[i].music_ids[j]);
            }
        }
    }
}
