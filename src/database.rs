use data_type::{Album, Artist, Music};
use std::collections::HashMap;
use std::fs;

pub fn load_albums_table(db_path: &str) -> HashMap<String, Album> {
    println!("loading albums table...");
    let json = fs::read_to_string(db_path).unwrap();
    let albums = Album::decode_albums_from_json(&json);
    let mut albums_table = HashMap::new();

    for album in &albums {
        albums_table.insert(album.id.clone(), Album::copy(album));
    }

    albums_table
}

pub fn load_artists_table(db_path: &str) -> HashMap<String, Artist> {
    println!("loading artists table...");
    let json = fs::read_to_string(db_path).unwrap();
    let artists = Artist::decode_artists_from_json(&json);
    let mut artists_table = HashMap::new();

    for artist in &artists {
        artists_table.insert(artist.id.clone(), Artist::copy(artist));
    }

    artists_table
}

pub fn load_musics_table(db_path: &str) -> HashMap<String, Music> {
    println!("loading musics table...");
    let json = fs::read_to_string(db_path).unwrap();
    let musics = Music::decode_musics_from_json(&json);
    let mut musics_table = HashMap::new();

    for music in &musics {
        musics_table.insert(music.id.clone(), Music::copy(music));
    }

    musics_table
}

#[cfg(test)]
mod test {
    use super::*;

    fn assert_album(expected: &Album, actual: &Album) {
        assert_eq!(expected.id, actual.id);
        assert_eq!(expected.title, actual.title);
        assert_eq!(expected.artist_id, actual.artist_id);

        let len = expected.music_ids.len();
        assert_eq!(len, actual.music_ids.len());

        for i in 0..len {
            assert_eq!(expected.music_ids[i], actual.music_ids[i]);
        }
    }

    #[test]
    fn load_albums_table_test() {
        const DB_PATH: &str = "./test_db/albums.json";

        let table = load_albums_table(DB_PATH);
        assert_eq!(2, table.len());

        let mut expected_album = Album::new();
        expected_album.id = String::from("1");
        expected_album.title = String::from("album1");
        expected_album.artist_id = String::from("1");
        expected_album.music_ids.push(String::from("1"));
        expected_album.music_ids.push(String::from("2"));
        expected_album.music_ids.push(String::from("3"));
        assert_album(&expected_album, table.get("1").unwrap());

        let mut expected_album = Album::new();
        expected_album.id = String::from("2");
        expected_album.title = String::from("アルバム２");
        expected_album.artist_id = String::from("2");
        expected_album.music_ids.push(String::from("4"));
        expected_album.music_ids.push(String::from("5"));
        expected_album.music_ids.push(String::from("6"));
        assert_album(&expected_album, table.get("2").unwrap());
    }

    fn assert_artist(expected: &Artist, actual: &Artist) {
        assert_eq!(expected.id, actual.id);
        assert_eq!(expected.name, actual.name);

        let len = expected.music_ids.len();
        assert_eq!(len, actual.music_ids.len());

        for i in 0..len {
            assert_eq!(expected.music_ids[i], actual.music_ids[i]);
        }
    }

    #[test]
    fn load_artists_table_test() {
        const DB_PATH: &str = "./test_db/artists.json";

        let table = load_artists_table(DB_PATH);
        assert_eq!(2, table.len());

        let mut expected_artist = Artist::new();
        expected_artist.id = String::from("1");
        expected_artist.name = String::from("artist1");
        expected_artist.music_ids.push(String::from("1"));
        expected_artist.music_ids.push(String::from("2"));
        expected_artist.music_ids.push(String::from("3"));
        assert_artist(&expected_artist, table.get("1").unwrap());

        let mut expected_artist = Artist::new();
        expected_artist.id = String::from("2");
        expected_artist.name = String::from("アーティスト２");
        expected_artist.music_ids.push(String::from("4"));
        expected_artist.music_ids.push(String::from("5"));
        expected_artist.music_ids.push(String::from("6"));
        assert_artist(&expected_artist, table.get("2").unwrap());
    }

    fn assert_music(expected: &Music, actual: &Music) {
        assert_eq!(expected.id, actual.id);
        assert_eq!(expected.title, actual.title);
        assert_eq!(expected.artist_id, actual.artist_id);
        assert_eq!(expected.album_id, actual.album_id);
    }

    #[test]
    fn load_musics_table_test() {
        const DB_PATH: &str = "./test_db/musics.json";

        let table = load_musics_table(DB_PATH);
        assert_eq!(2, table.len());

        let mut expected_music = Music::new();
        expected_music.id = String::from("1");
        expected_music.title = String::from("music1");
        expected_music.artist_id = String::from("1");
        expected_music.album_id = String::from("1");
        assert_music(&expected_music, table.get("1").unwrap());

        let mut expected_music = Music::new();
        expected_music.id = String::from("2");
        expected_music.title = String::from("ミュージック２");
        expected_music.artist_id = String::from("2");
        expected_music.album_id = String::from("2");
        assert_music(&expected_music, table.get("2").unwrap());
    }
}
