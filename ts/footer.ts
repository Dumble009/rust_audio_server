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
import { FavoriteIcon } from './favorite';

const FOOTER_HTML_ID = 'footer';
const PROGRESS_BAR_HTML_ID = 'progress-bar';
const NOW_PLAYING_THUMBNAIL_HTML_ID = 'now-playing-thumbnail';
const NOW_PLAYING_TITLE_HTML_ID = 'now-playing-title';
const NOW_PLAYING_ARTIST_HTML_ID = 'now-playing-artist';
const NOW_PLAYING_FAVORITE_ICON_HTML_ID = 'now-playing-favorite-icon';
const MAIN_PLAY_BUTTON_HTML_ID = 'main-play-button';

export class Footer {
    footer: HTMLDivElement = document.createElement('div');
    progress_bar: HTMLInputElement = document.createElement('input');
    now_playing_thumbnail: HTMLImageElement = document.createElement('img');
    now_playing_title: HTMLSpanElement = document.createElement('span');
    now_playing_artist: HTMLSpanElement = document.createElement('span');
    favorite_icon: FavoriteIcon = new FavoriteIcon();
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
        this.now_playing_thumbnail.src = './apple-touch-icon.png';
        this.footer.appendChild(this.now_playing_thumbnail);

        const now_playing_info = document.createElement('div');
        now_playing_info.classList.add('sm:h-32');
        now_playing_info.classList.add('sm:w-256');
        now_playing_info.classList.add('lg:h-16');
        now_playing_info.classList.add('lg:w-128');
        now_playing_info.classList.add('m-4');
        now_playing_info.classList.add('grid');
        now_playing_info.classList.add('grid-cols-1');
        now_playing_info.classList.add('basis-1/5');
        this.footer.appendChild(now_playing_info);

        this.now_playing_title.id = NOW_PLAYING_TITLE_HTML_ID;
        this.now_playing_title.classList.add(TITLE_TEXT_COLOR);
        this.now_playing_title.classList.add('truncate');
        this.now_playing_title.classList.add('sm:text-4xl');
        this.now_playing_title.classList.add('lg:text-base');
        this.now_playing_title.textContent = '';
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
        this.now_playing_artist.classList.add('basis-5/6');
        this.now_playing_artist.textContent = '';
        now_playing_artist_and_favorite_icon.appendChild(
            this.now_playing_artist
        );

        const favorite_icon_element =
            this.favorite_icon.make_favorite_icon_element('');
        favorite_icon_element.id = NOW_PLAYING_FAVORITE_ICON_HTML_ID;
        favorite_icon_element.classList.add('sm:h-10');
        favorite_icon_element.classList.add('lg:h-5');
        favorite_icon_element.classList.add('aspect-square');
        now_playing_artist_and_favorite_icon.appendChild(favorite_icon_element);

        this.progress_bar.type = 'range';
        this.progress_bar.value = '0';
        this.progress_bar.step = '0.1';
        this.progress_bar.id = PROGRESS_BAR_HTML_ID;
        this.progress_bar.onchange = () => {
            Player.get_instance().seek(Number(this.progress_bar.value));
        };
        this.progress_bar.classList.add('h-2');
        this.progress_bar.classList.add('basis-3/5');
        this.progress_bar.classList.add('mr-16');
        this.progress_bar.classList.add('accent-orange-600');
        this.progress_bar.classList.add('bg-gray-800');
        this.footer.appendChild(this.progress_bar);

        const control = document.createElement('div') as HTMLDivElement;
        control.classList.add('w-64');
        control.classList.add('h-full');
        control.classList.add('basis-1/5');
        control.classList.add('flex');
        control.classList.add('justify-center');
        control.classList.add('sm:invisible');
        control.classList.add('lg:visible');
        this.footer.appendChild(control);

        const skip_backward = document.createElement('img') as HTMLImageElement;
        skip_backward.src = './imgs/prev_icon.svg';
        skip_backward.classList.add('w-12');
        skip_backward.classList.add('active:scale-90');
        skip_backward.onclick = () => {
            Player.get_instance().prev_track();
        };
        control.appendChild(skip_backward);

        const seek_backward = document.createElement('img') as HTMLImageElement;
        seek_backward.src = './imgs/seek_backward_icon.svg';
        seek_backward.classList.add('w-12');
        seek_backward.classList.add('active:scale-90');
        seek_backward.onclick = () => {
            Player.get_instance().seek_backward(10);
        };
        control.appendChild(seek_backward);

        const play_stop = document.createElement('img') as HTMLImageElement;
        play_stop.src = './imgs/play_icon.svg';
        play_stop.classList.add('w-16');
        play_stop.classList.add('active:scale-90');
        play_stop.id = MAIN_PLAY_BUTTON_HTML_ID;
        play_stop.onclick = () => {
            Player.get_instance().toggle_play();
        };
        control.appendChild(play_stop);

        const seek_forward = document.createElement('img') as HTMLImageElement;
        seek_forward.src = './imgs/seek_forward_icon.svg';
        seek_forward.classList.add('w-12');
        seek_forward.classList.add('active:scale-90');
        seek_forward.onclick = () => {
            Player.get_instance().seek_forward(10);
        };
        control.appendChild(seek_forward);

        const skip_forward = document.createElement('img') as HTMLImageElement;
        skip_forward.src = './imgs/next_icon.svg';
        skip_forward.classList.add('w-12');
        skip_forward.classList.add('active:scale-90');
        skip_forward.onclick = () => {
            Player.get_instance().next_track();
        };
        control.appendChild(skip_forward);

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

        this.favorite_icon.change_music_id(music.id);
    }

    change_play_button_state(is_playing: boolean) {
        const play_stop_button = document.getElementById(
            MAIN_PLAY_BUTTON_HTML_ID
        ) as HTMLImageElement;
        if (is_playing) {
            play_stop_button.src = './imgs/stop_icon.svg';
        } else {
            play_stop_button.src = './imgs/play_icon.svg';
        }
    }

    move_progress_to_end() {
        this.progress_bar.value = this.progress_bar.max;
    }
}
