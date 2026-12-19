import type { MusicDB, AlbumDB, ArtistDB, FavoriteMusics } from './base_types';
import { Database } from './database';
import { Header } from './header';
import { Search } from './search';
import { MainList } from './main_list';
import { Footer } from './footer';
import { Player } from './player';
import { Favorite } from './favorite';

window.onload = function () {
    const root = document.getElementById('root') as HTMLDivElement;
    root.classList.add('bg-gray-900');
    root.classList.add('min-w-lvw');
    root.classList.add('min-h-lvh');

    root.appendChild(Header.get_instance().make_header());
    root.appendChild(Search.get_instance().make_search_result());
    root.appendChild(MainList.get_instance().make_main_list());
    root.appendChild(Footer.get_instance().make_footer());
    root.appendChild(Player.get_instance().make_player());

    fetch('/data/musics.json')
        .then((response) => response.json())
        .then((data) => {
            const music_db = data as MusicDB;
            Database.get_instance().set_music_db(music_db);
        });

    fetch('/data/albums.json')
        .then((response) => response.json())
        .then((data) => {
            const album_db = data as AlbumDB;
            Database.get_instance().set_album_db(album_db);
        });

    fetch('/data/artists.json')
        .then((response) => response.json())
        .then((data) => {
            const artist_db = data as ArtistDB;
            Database.get_instance().set_artist_db(artist_db);
        });

    fetch('/favorite')
        .then((response) => response.json())
        .then((data) => {
            const favorite_musics = data as FavoriteMusics;
            Favorite.get_instance().set_favorite_musics(favorite_musics);
        });
};
