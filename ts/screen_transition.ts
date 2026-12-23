// 表示する画面の変更処理を定義する場所

import { MainList } from './main_list';
import { Database } from './database';
import { album_to_playList, artist_to_playList } from './base_types';
import { Search } from './search';
import { Favorite } from './favorite';
import { Player } from './player';

export function switch_search_result_and_main_list(
    show_search_result: boolean
) {
    Search.get_instance().set_hidden(!show_search_result);
    MainList.get_instance().set_hidden(show_search_result);
    window.scrollTo({ top: 0 });
}

export function show_albums() {
    const albums = [];
    for (const album of Database.get_instance().album_table.values()) {
        albums.push(album.id);
    }

    MainList.get_instance().set_albums_to_list(albums);
    switch_search_result_and_main_list(false);
}

export function show_favorites() {
    MainList.get_instance().open_playlist(
        Favorite.get_instance().get_playlist()
    );
    switch_search_result_and_main_list(false);
}

export function show_album_content(album_id: string) {
    const album = Database.get_instance().album_table.get(album_id);
    if (album == null) {
        return;
    }

    MainList.get_instance().open_playlist(album_to_playList(album));
    switch_search_result_and_main_list(false);
}

export function show_artist_content(artist_id: string) {
    const artist = Database.get_instance().artists_table.get(artist_id);
    if (artist == null) {
        return;
    }

    MainList.get_instance().open_playlist(artist_to_playList(artist));
    switch_search_result_and_main_list(false);
}

export function show_current_playlist() {
    const music_ids = Player.get_instance().playback_infos.map((p) => {
        return p.music_id;
    });

    const playlist = {
        id: '',
        title: 'Now Playing',
        artist_id: '',
        music_ids: music_ids,
    };

    MainList.get_instance().open_playlist(playlist);
    switch_search_result_and_main_list(false);
}
