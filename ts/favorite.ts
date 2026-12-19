import type { FavoriteMusics, PlayList } from './base_types';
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
    }

    push_favorite_music(music_id: string) {
        this.favorite_musics.push(music_id);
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
