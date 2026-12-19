import type {
    Music,
    Album,
    Artist,
    MusicDB,
    AlbumDB,
    ArtistDB,
} from './base_types';

export class Database {
    music_table: Map<string, Music> = new Map<string, Music>();
    album_table: Map<string, Album> = new Map<string, Album>();
    artists_table: Map<string, Artist> = new Map<string, Artist>();
    private static instance: Database = new Database();

    static get_instance(): Database {
        return Database.instance;
    }

    set_music_db(music_db: MusicDB) {
        for (const music of music_db.musics) {
            this.music_table.set(music.id, music);
        }
    }

    set_album_db(album_db: AlbumDB) {
        for (const album of album_db.albums) {
            this.album_table.set(album.id, album);
        }
    }

    set_artist_db(artist_db: ArtistDB) {
        for (const artist of artist_db.artists) {
            this.artists_table.set(artist.id, artist);
        }
    }
}
