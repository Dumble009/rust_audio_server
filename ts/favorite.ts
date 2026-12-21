import type { FavoriteMusics, PlayList } from './base_types';

const FAVORITE_ICON_CLASS = 'favorite-icon';

export class Favorite {
    private static instance: Favorite = new Favorite();
    favorite_musics: Array<string> = new Array<string>();

    static get_instance(): Favorite {
        return Favorite.instance;
    }

    is_favorite_music(music_id: string): boolean {
        const found = this.favorite_musics.find((id) => id == music_id);

        return found != null;
    }

    get_favorite_icon_url(is_favorite: boolean) {
        return is_favorite ? './imgs/favorite.svg' : './imgs/not_favorite.svg';
    }

    set_favorite_musics(favorite_musics: FavoriteMusics) {
        for (const music of favorite_musics.music_ids) {
            this.favorite_musics.push(music);
        }
    }

    remove_favorite_music(music_id: string) {
        const idx = this.favorite_musics.indexOf(music_id);
        if (idx >= 0) {
            this.favorite_musics.splice(idx, 1);
        }
        this.change_favorite_icons_state(music_id, false);
    }

    push_favorite_music(music_id: string) {
        this.favorite_musics.push(music_id);
        this.change_favorite_icons_state(music_id, true);
    }

    private change_favorite_icons_state(
        music_id: string,
        is_favorite: boolean
    ) {
        const favorite_icons =
            document.getElementsByClassName(FAVORITE_ICON_CLASS);

        for (const favorite_icon of favorite_icons) {
            const favorite_icon_element = favorite_icon as HTMLImageElement;
            if (favorite_icon_element.dataset.music_id != music_id) {
                continue;
            }

            favorite_icon_element.src = this.get_favorite_icon_url(is_favorite);
        }
    }

    get_favorite_playlist_id() {
        return 'favorite';
    }

    get_playlist(): PlayList {
        const playList = {
            id: this.get_favorite_playlist_id(),
            title: 'お気に入り',
            artist_id: '',
            music_ids: this.favorite_musics,
        };

        return playList;
    }
}

export class FavoriteIcon {
    music_id: string = '';
    icon_element: HTMLImageElement = document.createElement('img');
    make_favorite_icon_element(music_id: string): HTMLImageElement {
        this.music_id = music_id;
        const favorite_icon = this.icon_element as HTMLImageElement;

        const is_favorite = Favorite.get_instance().is_favorite_music(
            this.music_id
        );
        favorite_icon.src =
            Favorite.get_instance().get_favorite_icon_url(is_favorite);
        favorite_icon.classList.add(FAVORITE_ICON_CLASS);
        favorite_icon.dataset.music_id = this.music_id;
        favorite_icon.onclick = () => {
            // 途中でお気に入り状態が変わっているかもしれないので、
            // 上の is_favorite を使わずに、クリックされた時に改めて判定する
            const is_favorite = Favorite.get_instance().is_favorite_music(
                this.music_id
            );

            if (is_favorite) {
                fetch('./favorite/' + this.music_id, { method: 'DELETE' });
                Favorite.get_instance().remove_favorite_music(this.music_id);
            } else {
                fetch('./favorite/' + this.music_id, { method: 'POST' });
                Favorite.get_instance().push_favorite_music(this.music_id);
            }

            favorite_icon.src =
                Favorite.get_instance().get_favorite_icon_url(!is_favorite);
        };

        return favorite_icon;
    }

    change_music_id(music_id: string) {
        this.music_id = music_id;
        this.icon_element.dataset.music_id = this.music_id;
        this.icon_element.src = Favorite.get_instance().get_favorite_icon_url(
            Favorite.get_instance().is_favorite_music(this.music_id)
        );
    }
}
