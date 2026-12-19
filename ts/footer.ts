import {
    HEADER_FOOTER_COLOR,
    TITLE_TEXT_COLOR,
    ARTIST_TEXT_COLOR,
} from './colors';
import { Player } from './player';
import type { Music } from './base_types';
import { Database } from './database';
import { MainList } from './main_list';
import { album_to_playList } from './base_types';
import { Favorite } from './favorite';

const FOOTER_HTML_ID = 'footer';
const PROGRESS_BAR_HTML_ID = 'progress-bar';
const NOW_PLAYING_THUMBNAIL_HTML_ID = 'now-playing-thumbnail';
const NOW_PLAYING_TITLE_HTML_ID = 'now-playing-title';
const NOW_PLAYING_ARTIST_HTML_ID = 'now-playing-artist';
const NOW_PLAYING_FAVORITE_ICON_HTML_ID = 'now-playing-favorite-icon';

export class Footer {
    footer: HTMLDivElement = document.createElement('div');
    progress_bar: HTMLInputElement = document.createElement('input');
    now_playing_thumbnail: HTMLImageElement = document.createElement('img');
    now_playing_title: HTMLSpanElement = document.createElement('span');
    now_playing_artist: HTMLSpanElement = document.createElement('span');
    favorite_icon: HTMLImageElement = document.createElement('img');
    private static instance: Footer = new Footer();

    static get_instance(): Footer {
        return Footer.instance;
    }

    make_footer(): HTMLDivElement {
        this.footer.id = FOOTER_HTML_ID;

        this.footer.classList.add('flex');
        this.footer.classList.add('flex-row');
        this.footer.classList.add(HEADER_FOOTER_COLOR);
        this.footer.classList.add('fixed');
        this.footer.classList.add('bottom-0');
        this.footer.classList.add('left-0');
        this.footer.classList.add('right-0');
        this.footer.classList.add('items-center');
        this.footer.classList.add('sm:h-48');
        this.footer.classList.add('lg:h-24');

        this.now_playing_thumbnail.id = NOW_PLAYING_THUMBNAIL_HTML_ID;
        this.now_playing_thumbnail.classList.add('sm:h-32');
        this.now_playing_thumbnail.classList.add('sm:w-32');
        this.now_playing_thumbnail.classList.add('lg:h-16');
        this.now_playing_thumbnail.classList.add('lg:w-16');
        this.now_playing_thumbnail.classList.add('m-4');
        this.now_playing_thumbnail.classList.add('rounded-sm');
        this.now_playing_thumbnail.classList.add('transition');
        this.now_playing_thumbnail.classList.add('hover:contrast-75');
        this.now_playing_thumbnail.classList.add('active:scale-90');
        this.now_playing_thumbnail.src = './thumbnails/873463332394794274';
        this.footer.appendChild(this.now_playing_thumbnail);

        const now_playing_info = document.createElement('div');
        now_playing_info.classList.add('sm:h-32');
        now_playing_info.classList.add('sm:w-256');
        now_playing_info.classList.add('lg:h-16');
        now_playing_info.classList.add('lg:w-128');
        now_playing_info.classList.add('m-4');
        now_playing_info.classList.add('grid');
        now_playing_info.classList.add('grid-cols-1');
        this.footer.appendChild(now_playing_info);

        this.now_playing_title.id = NOW_PLAYING_TITLE_HTML_ID;
        this.now_playing_title.classList.add(TITLE_TEXT_COLOR);
        this.now_playing_title.classList.add('truncate');
        this.now_playing_title.classList.add('sm:text-4xl');
        this.now_playing_title.classList.add('lg:text-base');
        this.now_playing_title.textContent =
            '新しい大冒険 ～fromひと夏の大冒険～';
        now_playing_info.appendChild(this.now_playing_title);

        const now_playing_artist_and_favorite_icon = document.createElement(
            'div'
        ) as HTMLDivElement;
        now_playing_artist_and_favorite_icon.classList.add('flex');
        now_playing_info.appendChild(now_playing_artist_and_favorite_icon);

        this.now_playing_artist.id = NOW_PLAYING_ARTIST_HTML_ID;
        this.now_playing_artist.classList.add(ARTIST_TEXT_COLOR);
        this.now_playing_artist.classList.add('truncate');
        this.now_playing_artist.classList.add('sm:text-4xl');
        this.now_playing_artist.classList.add('lg:text-base');
        this.now_playing_artist.classList.add('w-3/4');
        this.now_playing_artist.textContent = 'カラオケ';
        now_playing_artist_and_favorite_icon.appendChild(
            this.now_playing_artist
        );

        this.favorite_icon.src = './imgs/not_favorite.svg';
        this.favorite_icon.id = NOW_PLAYING_FAVORITE_ICON_HTML_ID;
        this.favorite_icon.classList.add('sm:h-10');
        this.favorite_icon.classList.add('lg:h-5');
        this.favorite_icon.classList.add('aspect-square');
        now_playing_artist_and_favorite_icon.appendChild(this.favorite_icon);

        this.progress_bar.type = 'range';
        this.progress_bar.value = '0';
        this.progress_bar.step = '0.1';
        this.progress_bar.id = PROGRESS_BAR_HTML_ID;
        this.progress_bar.onchange = () => {
            Player.get_instance().seek(Number(this.progress_bar.value));
        };
        this.progress_bar.classList.add('h-2');
        this.progress_bar.classList.add('w-full');
        this.progress_bar.classList.add('mr-32');
        this.progress_bar.classList.add('accent-orange-600');
        this.progress_bar.classList.add('bg-gray-800');
        this.footer.appendChild(this.progress_bar);

        return this.footer;
    }

    update_progress_bar(max: string, current: string) {
        this.progress_bar.max = max;
        this.progress_bar.value = current;
    }

    set_now_playing_music(music: Music) {
        const thumbnail = document.getElementById(
            NOW_PLAYING_THUMBNAIL_HTML_ID
        ) as HTMLImageElement;
        thumbnail.src = '/thumbnails/' + music.id;
        thumbnail.onclick = () => {
            const album = Database.get_instance().album_table.get(
                music.album_id
            );
            if (album == null) {
                return;
            }

            MainList.get_instance().open_playlist(album_to_playList(album));
        };

        const title = document.getElementById(
            NOW_PLAYING_TITLE_HTML_ID
        ) as HTMLSpanElement;
        const title_text = music.title;
        if (title_text != null) {
            title.textContent = title_text;
        }

        const artist_name = document.getElementById(
            NOW_PLAYING_ARTIST_HTML_ID
        ) as HTMLSpanElement;
        const artist_id = music.artist_id;
        if (artist_id != null) {
            const artist = Database.get_instance().artists_table.get(artist_id);
            if (artist != null) {
                artist_name.textContent = artist.name;
            }
        }

        const favorite_icon = document.getElementById(
            NOW_PLAYING_FAVORITE_ICON_HTML_ID
        ) as HTMLImageElement;

        favorite_icon.src = Favorite.get_instance().get_favorite_icon_url(
            Favorite.get_instance().is_favorite_music(music.id)
        );
        favorite_icon.onclick = () => {
            const is_favorite = Favorite.get_instance().is_favorite_music(
                music.id
            );

            if (is_favorite) {
                fetch('./favorite/' + music.id, { method: 'DELETE' });
                Favorite.get_instance().remove_favorite_music(music.id);
            } else {
                fetch('./favorite/' + music.id, { method: 'POST' });
                Favorite.get_instance().push_favorite_music(music.id);
            }

            favorite_icon.src =
                Favorite.get_instance().get_favorite_icon_url(!is_favorite);
        };
    }

    move_progress_to_end() {
        this.progress_bar.value = this.progress_bar.max;
    }
}
