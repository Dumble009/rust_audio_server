export interface Music {
    id: string;
    title: string;
    artist_id: string;
    album_id: string;
}

export interface MusicDB {
    musics: Music[];
}

export interface Album {
    id: string;
    title: string;
    artist_id: string;
    music_ids: string[];
}

export interface AlbumDB {
    albums: Album[];
}

export interface Artist {
    id: string;
    name: string;
    music_ids: string[];
}

export interface ArtistDB {
    artists: Artist[];
}

export interface PlaybackInfo {
    music_id: string;
    starts_from_msec: number;
    duration_msec: number;
}

export interface SearchResult {
    musics: string[];
    albums: string[];
    artists: string[];
}

export interface PlayList {
    id: string;
    title: string;
    artist_id: string;
    music_ids: string[];
}

export interface FavoriteMusics {
    music_ids: string[];
}

export function album_to_playList(album: Album): PlayList {
    const playlist = {
        id: album.id,
        title: album.title,
        artist_id: album.artist_id,
        music_ids: album.music_ids,
    };

    return playlist;
}

export function artist_to_playList(artist: Artist): PlayList {
    const playlist = {
        id: artist.id,
        title: artist.name,
        artist_id: '',
        music_ids: artist.music_ids,
    };

    return playlist;
}
