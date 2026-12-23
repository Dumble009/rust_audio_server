import type { PlayList } from './base_types';
import { Database } from './database';
import { make_patched_thumbnail } from './util';
import { make_album_list_item, make_music_list_item } from './common_html_item';
import { Favorite } from './favorite';
import { Player } from './player';
import { TITLE_TEXT_COLOR, ARTIST_TEXT_COLOR } from './colors';

const LIST_HTML_ID = 'main-list';
export class MainList {
    list: HTMLDivElement = document.createElement('div');
    private static instance: MainList = new MainList();

    static get_instance(): MainList {
        return MainList.instance;
    }

    clear_list() {
        const list = document.getElementById(LIST_HTML_ID) as HTMLDivElement;
        if (list == null) {
            return;
        }

        // まずリストの要素を全削除する
        while (list.firstChild != null) {
            list.removeChild(list.firstChild);
        }

        list.classList.remove(...list.classList);
    }

    set_hidden(hidden: boolean) {
        this.list.hidden = hidden;
    }

    open_playlist(playlist: PlayList) {
        this.clear_list();

        this.list.classList.add('mt-3');
        this.list.classList.add('ml-3');
        this.list.classList.add('mr-3');
        this.list.classList.add('divide-y');
        this.list.classList.add('divide-gray-500');

        const padding = document.createElement('div') as HTMLDivElement;
        padding.classList.add('sm:col-span-2');
        padding.classList.add('lg:col-span-6');
        padding.classList.add('sm:h-48');
        padding.classList.add('lg:h-24');
        padding.classList.add('border-b-0');
        this.list.appendChild(padding);

        const album_header = document.createElement('div');
        album_header.classList.add('flex');
        this.list.appendChild(album_header);

        const thumbnail_holder = document.createElement(
            'div'
        ) as HTMLDivElement;
        thumbnail_holder.classList.add('sm:basis-1/3');
        thumbnail_holder.classList.add('lg:basis-1/12');
        thumbnail_holder.classList.add('mb-4');
        thumbnail_holder.classList.add('relative');
        thumbnail_holder.classList.add('absolute');
        thumbnail_holder.classList.add('sm:rounded-xl');
        thumbnail_holder.classList.add('lg:rounded-sm');
        thumbnail_holder.classList.add('transition');
        thumbnail_holder.classList.add('hover:contrast-75');
        thumbnail_holder.classList.add('active:scale-90');
        album_header.appendChild(thumbnail_holder);

        if (playlist.id != Favorite.get_instance().get_favorite_playlist_id()) {
            const thumbnail = document.createElement('img') as HTMLImageElement;
            thumbnail.src = '/thumbnails/' + playlist.music_ids[0];
            thumbnail.classList.add('w-full');
            thumbnail.classList.add('aspect-square');
            thumbnail_holder.appendChild(thumbnail);
        } else {
            thumbnail_holder.classList.add('grid');
            thumbnail_holder.classList.add('grid-cols-2');
            make_patched_thumbnail(
                thumbnail_holder,
                playlist.music_ids.slice(0, 4)
            );
        }

        thumbnail_holder.onclick = () => {
            Player.get_instance().play_playList(playlist, false);
        };

        const album_info = document.createElement('div');
        album_info.classList.add('grid');
        album_info.classList.add('grid-cols-1');
        album_info.classList.add('sm:basis-2/3');
        album_info.classList.add('sm:basis-11/12');
        album_header.appendChild(album_info);

        const album_title = document.createElement('span');
        album_title.textContent = playlist.title;
        album_title.classList.add(TITLE_TEXT_COLOR);
        album_title.classList.add('my-auto');
        album_title.classList.add('sm:text-6xl');
        album_title.classList.add('lg:text-4xl');
        album_title.classList.add('m-8');
        album_info.appendChild(album_title);

        const artist_and_random_play = document.createElement('div');
        artist_and_random_play.classList.add('flex');
        album_info.appendChild(artist_and_random_play);

        const artist = Database.get_instance().artists_table.get(
            playlist.artist_id
        );
        if (artist != null) {
            const album_artist_name = document.createElement('span');
            album_artist_name.textContent = artist.name;
            album_artist_name.classList.add(ARTIST_TEXT_COLOR);
            album_artist_name.classList.add('sm:text-4xl');
            album_artist_name.classList.add('lg:text-base');
            album_artist_name.classList.add('my-auto');
            album_artist_name.classList.add('m-8');
            artist_and_random_play.appendChild(album_artist_name);
        }

        const random_play_button = document.createElement(
            'button'
        ) as HTMLButtonElement;
        random_play_button.classList.add('bg-orange-400');
        random_play_button.classList.add('rounded-full');
        random_play_button.classList.add('transition');
        random_play_button.classList.add('hover:bg-orange-500');
        random_play_button.classList.add('active:scale-90');
        random_play_button.classList.add('sm:h-12');
        random_play_button.classList.add('sm:w-24');
        random_play_button.classList.add('lg:h-8');
        random_play_button.classList.add('lg:w-12');
        random_play_button.classList.add('my-auto');
        if (artist == null) {
            // アーティスト名が出ない場合はその分マージンを空ける
            random_play_button.classList.add('m-8');
        }
        random_play_button.onclick = () => {
            Player.get_instance().play_playList(playlist, true);
        };

        const random_img = document.createElement('img') as HTMLImageElement;
        random_img.src = '/imgs/shuffle_icon.svg';
        random_img.classList.add('rounded-full');
        random_img.classList.add('h-full');
        random_img.classList.add('w-full');
        random_img.classList.add('mx-auto');
        random_img.classList.add('my-auto');
        random_img.classList.add('stroke-cyan-500');
        random_play_button.appendChild(random_img);
        artist_and_random_play.appendChild(random_play_button);

        for (const music_id of playlist.music_ids) {
            const music = Database.get_instance().music_table.get(music_id);
            if (music == null) {
                continue;
            }

            this.list.appendChild(make_music_list_item(music));
        }

        const foot_padding = document.createElement('div') as HTMLDivElement;
        foot_padding.classList.add('sm:h-48');
        foot_padding.classList.add('lg:h-24');
        this.list.appendChild(foot_padding);
    }

    set_albums_to_list(album_ids: string[]) {
        this.clear_list();
        window.scrollTo({ top: 0 });

        const list = document.getElementById(LIST_HTML_ID) as HTMLDivElement;
        list.classList.add('grid');
        list.classList.add('sm:grid-cols-2');
        list.classList.add('lg:grid-cols-6');
        list.classList.add('gap-8');
        list.classList.add('mt-3');
        list.classList.add('ml-3');
        list.classList.add('mr-3');

        const header_padding = document.createElement('div') as HTMLDivElement;
        header_padding.classList.add('sm:col-span-2');
        header_padding.classList.add('lg:col-span-6');
        header_padding.classList.add('sm:h-48');
        header_padding.classList.add('lg:h-24');
        list.appendChild(header_padding);

        for (const album_id of album_ids) {
            const album = Database.get_instance().album_table.get(album_id);
            if (album == null) {
                continue;
            }

            list.appendChild(make_album_list_item(album));
        }

        const footer_padding = document.createElement('div') as HTMLDivElement;
        footer_padding.classList.add('sm:col-span-2');
        footer_padding.classList.add('lg:col-span-6');
        footer_padding.classList.add('sm:h-48');
        footer_padding.classList.add('lg:h-24');
        list.appendChild(footer_padding);
    }

    make_main_list(): HTMLDivElement {
        this.list.id = LIST_HTML_ID;

        return this.list;
    }
}
