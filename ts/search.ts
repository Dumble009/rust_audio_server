import { HEADER_FOOTER_COLOR } from './colors';
import type { SearchResult } from './base_types';
import { Database } from './database';
import { make_music_list_item, make_album_list_item } from './common_html_item';
import { make_patched_thumbnail } from './util';
import { show_artist_content } from './screen_transition';

const SEARCH_RESULT_HTML_ID = 'search-result';
const SEARCH_RESULT_SONGS_LIST_HTML_ID = 'search-result-songs-list';
const SEARCH_RESULT_ALBUMS_LIST_HTML_ID = 'search-result-albums-list';
const SEARCH_RESULT_ARTISTS_LIST_HTML_ID = 'search-result-artists-list';

export class Search {
    search_result: HTMLDivElement = document.createElement('div');
    private static instance: Search = new Search();

    static get_instance(): Search {
        return Search.instance;
    }

    make_search_result(): HTMLDivElement {
        this.search_result.id = SEARCH_RESULT_HTML_ID;

        this.search_result.classList.add('min-h-lvh');
        this.search_result.classList.add('min-w-lvw');
        this.search_result.classList.add('h-fit');
        this.search_result.classList.add('p-8');
        this.search_result.classList.add(HEADER_FOOTER_COLOR);
        this.search_result.hidden = true;

        const header_padding = document.createElement('div') as HTMLDivElement;
        header_padding.classList.add('sm:h-48');
        header_padding.classList.add('lg:h-24');
        this.search_result.appendChild(header_padding);

        function set_title_class(title: HTMLSpanElement) {
            title.classList.add('text-white');
            title.classList.add('sm:text-6xl');
            title.classList.add('lg:text-4xl');
        }

        const songs_title = document.createElement('span') as HTMLSpanElement;
        songs_title.textContent = 'Songs';
        set_title_class(songs_title);
        this.search_result.appendChild(songs_title);

        const songs_list = document.createElement('div') as HTMLDivElement;
        songs_list.id = SEARCH_RESULT_SONGS_LIST_HTML_ID;
        this.search_result.appendChild(songs_list);

        const gap1 = document.createElement('div') as HTMLDivElement;
        gap1.classList.add('sm:h-10');
        gap1.classList.add('lg:h-5');
        this.search_result.appendChild(gap1);

        const album_title = document.createElement('span') as HTMLSpanElement;
        album_title.textContent = 'Albums';
        set_title_class(album_title);
        this.search_result.appendChild(album_title);

        const albums_list = document.createElement('div') as HTMLDivElement;
        albums_list.id = SEARCH_RESULT_ALBUMS_LIST_HTML_ID;
        albums_list.classList.add('grid');
        albums_list.classList.add('sm:grid-cols-2');
        albums_list.classList.add('lg:grid-cols-6');
        albums_list.classList.add('gap-8');
        albums_list.classList.add('mt-3');
        albums_list.classList.add('ml-3');
        albums_list.classList.add('mr-3');
        this.search_result.appendChild(albums_list);

        const gap2 = document.createElement('div') as HTMLDivElement;
        gap2.classList.add('sm:h-10');
        gap2.classList.add('lg:h-5');
        this.search_result.appendChild(gap2);

        const artist_title = document.createElement('span') as HTMLSpanElement;
        artist_title.textContent = 'Artists';
        set_title_class(artist_title);
        this.search_result.appendChild(artist_title);

        const artists_list = document.createElement('div') as HTMLDivElement;
        artists_list.id = SEARCH_RESULT_ARTISTS_LIST_HTML_ID;
        artists_list.classList.add('grid');
        artists_list.classList.add('sm:grid-cols-2');
        artists_list.classList.add('lg:grid-cols-6');
        artists_list.classList.add('gap-10');
        artists_list.classList.add('mt-3');
        artists_list.classList.add('ml-3');
        this.search_result.appendChild(artists_list);

        const footer_padding = document.createElement('div') as HTMLDivElement;
        footer_padding.classList.add('sm:h-48');
        footer_padding.classList.add('lg:h-24');
        this.search_result.appendChild(footer_padding);

        return this.search_result;
    }

    show_search_result(search_result: SearchResult) {
        const songs_list = document.getElementById(
            SEARCH_RESULT_SONGS_LIST_HTML_ID
        ) as HTMLDivElement;

        while (songs_list.firstChild != null) {
            songs_list.removeChild(songs_list.firstChild);
        }

        for (const music_id of search_result.musics) {
            const music = Database.get_instance().music_table.get(music_id);
            if (music == null) {
                continue;
            }
            songs_list.appendChild(make_music_list_item(music));
        }

        const albums_list = document.getElementById(
            SEARCH_RESULT_ALBUMS_LIST_HTML_ID
        ) as HTMLDivElement;

        while (albums_list.firstChild != null) {
            albums_list.removeChild(albums_list.firstChild);
        }

        for (const album_id of search_result.albums) {
            const album = Database.get_instance().album_table.get(album_id);
            if (album == null) {
                continue;
            }

            albums_list.appendChild(make_album_list_item(album));
        }

        const artists_list = document.getElementById(
            SEARCH_RESULT_ARTISTS_LIST_HTML_ID
        ) as HTMLDivElement;

        while (artists_list.firstChild != null) {
            artists_list.removeChild(artists_list.firstChild);
        }

        for (const artist_id of search_result.artists) {
            const artist = Database.get_instance().artists_table.get(artist_id);
            if (artist == null) {
                continue;
            }

            const list_item = document.createElement('div') as HTMLDivElement;
            list_item.classList.add('w-full');
            list_item.classList.add('sm:h-150');
            list_item.classList.add('lg:h-85');
            list_item.classList.add('rounded-sm');

            const thumbnail = document.createElement('div') as HTMLDivElement;
            thumbnail.classList.add('grid');
            thumbnail.classList.add('sm:w-100');
            thumbnail.classList.add('sm:h-100');
            thumbnail.classList.add('lg:w-85');
            thumbnail.classList.add('lg:h-85');
            thumbnail.classList.add('grid-cols-2');
            thumbnail.classList.add('transition');
            thumbnail.classList.add('hover:contrast-75');
            thumbnail.classList.add('active:scale-90');
            list_item.appendChild(thumbnail);

            const represent_music_ids = new Array<string>();
            for (let i: number = 0; i < 4; i++) {
                const music_id =
                    artist.music_ids[
                        Math.floor(artist.music_ids.length / 4) * i
                    ];
                if (music_id == null) {
                    continue;
                }
                represent_music_ids.push(music_id);
            }
            make_patched_thumbnail(thumbnail, represent_music_ids);

            const artist_name = document.createElement(
                'span'
            ) as HTMLSpanElement;
            artist_name.textContent = artist.name;
            artist_name.classList.add('text-gray-300');
            artist_name.classList.add('lg:text-base');
            artist_name.classList.add('sm:text-4xl');
            list_item.appendChild(artist_name);
            list_item.onclick = () => {
                show_artist_content(artist.id);
            };

            artists_list.appendChild(list_item);
        }
        return this.search_result;
    }

    set_hidden(hidden: boolean) {
        this.search_result.hidden = hidden;
    }
}
