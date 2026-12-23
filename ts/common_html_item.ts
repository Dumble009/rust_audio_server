import type { Music, Album } from './base_types';
import { TITLE_TEXT_COLOR, ARTIST_TEXT_COLOR } from './colors';
import { Database } from './database';
import { artist_to_playList } from './base_types';
import { MainList } from './main_list';
import { show_album_content } from './screen_transition';
import { Player } from './player';
import { FavoriteIcon } from './favorite';

// 今再生している曲名の色を変えるために、各曲に、 id をクラスとして持たせている。
// そのクラス名を生成するための関数
export function get_music_title_class_name(music_id: string) {
    return 'music-title-' + music_id;
}

export function make_music_list_item(music: Music): HTMLDivElement {
    const listItem = document.createElement('div') as HTMLDivElement;
    listItem.classList.add('flex');
    listItem.classList.add('flex-row');
    listItem.classList.add('gap-4');
    listItem.classList.add('sm:h-32');
    listItem.classList.add('lg:h-16');

    const play_button = document.createElement('img') as HTMLImageElement;
    play_button.classList.add('sm:h-16');
    play_button.classList.add('lg:h-8');
    play_button.classList.add('my-auto');
    play_button.classList.add('transition');
    play_button.classList.add('active:scale-90');
    play_button.src = '/imgs/play_icon.svg';
    play_button.onclick = () => {
        Player.get_instance().play_music(music.id);
    };
    listItem.appendChild(play_button);

    const title = document.createElement('div') as HTMLDivElement;
    title.textContent = music.title;
    title.classList.add(TITLE_TEXT_COLOR);
    title.classList.add('sm:basis-2/3');
    title.classList.add('lg:basis-1/3');
    title.classList.add('sm:text-4xl');
    title.classList.add('lg:text-base');
    title.classList.add('my-auto');
    title.classList.add('truncate');
    title.classList.add(get_music_title_class_name(music.id));
    title.dataset.highlighted = 'false';
    title.classList.add('data-[highlighted=true]:text-orange-400');
    listItem.appendChild(title);

    const favorite_icon = new FavoriteIcon();
    const favorite_icon_element = favorite_icon.make_favorite_icon_element(
        music.id
    );
    favorite_icon_element.classList.add('sm:h-10');
    favorite_icon_element.classList.add('lg:h-5');
    favorite_icon_element.classList.add('my-auto');
    listItem.appendChild(favorite_icon_element);

    const artist = Database.get_instance().artists_table.get(music.artist_id);
    if (artist != null) {
        const artist_name = document.createElement('div') as HTMLDivElement;
        artist_name.textContent = artist.name;
        artist_name.classList.add(ARTIST_TEXT_COLOR);
        artist_name.classList.add('sm:text-4xl');
        artist_name.classList.add('lg:text-base');
        artist_name.classList.add('sm:basis-1/3');
        artist_name.classList.add('lg:basis-2/3');
        artist_name.classList.add('my-auto');
        artist_name.classList.add('truncate');
        artist_name.onclick = () => {
            MainList.get_instance().open_playlist(artist_to_playList(artist));
        };
        listItem.appendChild(artist_name);
    }

    return listItem;
}

export function make_album_list_item(album: Album): HTMLDivElement {
    const listItem = document.createElement('div') as HTMLDivElement;
    listItem.classList.add('w-full');
    listItem.classList.add('sm:h-150');
    listItem.classList.add('lg:h-85');
    listItem.classList.add('rounded-sm');
    listItem.onclick = () => show_album_content(album.id);

    if (album.music_ids.length > 0) {
        const first_music_id = album.music_ids[0];
        if (first_music_id != null) {
            const thumbnail = document.createElement('img') as HTMLImageElement;

            thumbnail.loading = 'lazy';
            thumbnail.src = './thumbnails/' + first_music_id;
            thumbnail.classList.add('sm:h-110');
            thumbnail.classList.add('lg:max-h-64');
            thumbnail.classList.add('aspect-square');
            thumbnail.classList.add('mx-auto');
            thumbnail.classList.add('sm:rounded-xl');
            thumbnail.classList.add('lg:rounded-sm');
            thumbnail.classList.add('transition');
            thumbnail.classList.add('hover:contrast-75');
            thumbnail.classList.add('active:scale-90');
            listItem.appendChild(thumbnail);
        }
    }

    const title = document.createElement('div') as HTMLDivElement;
    title.textContent = album.title;
    title.classList.add(TITLE_TEXT_COLOR);
    title.classList.add('sm:text-4xl');
    title.classList.add('lg:text-base');
    title.classList.add('line-clamp-2');
    listItem.appendChild(title);

    const artist = Database.get_instance().artists_table.get(album.artist_id);
    console.log(album.artist_id);
    if (artist != null) {
        const artist_name = document.createElement('div') as HTMLDivElement;
        artist_name.textContent = artist.name;
        artist_name.classList.add(ARTIST_TEXT_COLOR);
        artist_name.classList.add('sm:text-4xl');
        artist_name.classList.add('lg:text-base');
        artist_name.classList.add('truncate');
        listItem.appendChild(artist_name);
    }

    return listItem;
}
