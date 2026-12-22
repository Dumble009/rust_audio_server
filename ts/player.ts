import { Database } from './database';
import { get_thumbnail_url } from './util';
import type { PlaybackInfo, PlayList } from './base_types';
import { get_music_title_class_name } from './common_html_item';
import { Footer } from './footer';

const PLAYER_HTML_ID = 'audio-player';
export class Player {
    player: HTMLAudioElement = document.createElement('audio');
    playback_infos: Array<PlaybackInfo> = new Array<PlaybackInfo>();
    current_playback_info: PlaybackInfo | null = null;
    now_playing_music_id: string = '';
    private static instance: Player = new Player();

    constructor() {
        if (!('mediaSession' in navigator)) {
            return;
        }
    }

    next_track() {
        if (this.current_playback_info == null) {
            return;
        }

        let next_id = this.playback_infos.length;
        for (let i = 0; i < this.playback_infos.length; i++) {
            if (this.playback_infos[i] == this.current_playback_info) {
                next_id = i + 1;
            }
        }

        if (next_id == this.playback_infos.length) {
            return;
        }

        const next_playback_info = this.playback_infos[next_id];

        if (next_playback_info == null) {
            return;
        }

        this.player.currentTime = next_playback_info.starts_from_msec / 1000;
    }

    prev_track() {
        if (this.current_playback_info == null) {
            return;
        }

        let prev_id = -1;
        for (let i = 0; i < this.playback_infos.length; i++) {
            if (this.playback_infos[i] == this.current_playback_info) {
                prev_id = i - 1;
            }
        }

        if (prev_id == this.playback_infos.length) {
            return;
        }

        const prev_playback_info = this.playback_infos[prev_id];

        if (prev_playback_info == null) {
            return;
        }

        this.player.currentTime = prev_playback_info.starts_from_msec / 1000;
    }

    seek_forward(seek_secs: number) {
        const seek_time = this.player.currentTime + seek_secs;

        if (this.current_playback_info == null) {
            return;
        }

        this.player.currentTime = Math.min(
            seek_time,
            (this.current_playback_info.starts_from_msec +
                this.current_playback_info.duration_msec) /
                1000
        );
    }

    seek_backward(seek_secs: number) {
        const seek_time = this.player.currentTime - seek_secs;

        if (this.current_playback_info == null) {
            return;
        }

        this.player.currentTime = Math.max(
            seek_time,
            this.current_playback_info.starts_from_msec / 1000
        );
    }

    toggle_play() {
        if (this.player.paused) {
            this.player.play();
            Footer.get_instance().change_play_button_state(true);
        } else {
            this.player.pause();
            Footer.get_instance().change_play_button_state(false);
        }
    }

    private is_last_music(): boolean {
        return (
            this.current_playback_info ==
            this.playback_infos[this.playback_infos.length - 1]
        );
    }

    private is_first_music(): boolean {
        return this.current_playback_info == this.playback_infos[0];
    }

    static get_instance() {
        return Player.instance;
    }

    private set_media_session(musicId: string) {
        if (!('mediaSession' in navigator)) {
            return;
        }

        const artist_id =
            Database.get_instance().music_table.get(musicId)?.artist_id;
        if (artist_id == null) {
            return;
        }
        const title = Database.get_instance().music_table.get(musicId)?.title;
        const artist =
            Database.get_instance().artists_table.get(artist_id)?.name;
        const thumbnail_url = get_thumbnail_url(musicId);
        if (title == null || artist == null) {
            return;
        }

        navigator.mediaSession.metadata = new MediaMetadata({
            title: title,
            artist: artist,
            artwork: [
                {
                    src: thumbnail_url,
                    sizes: '355x355',
                },
            ],
        });

        if (this.current_playback_info == null) {
            return;
        }

        const state: MediaPositionState = {
            duration: this.current_playback_info.duration_msec / 1000,
            playbackRate: 1,
            position:
                this.player.currentTime -
                this.current_playback_info.starts_from_msec / 1000,
        };

        navigator.mediaSession.setPositionState(state);

        if (!this.is_last_music()) {
            navigator.mediaSession.setActionHandler('nexttrack', () => {
                this.next_track();
            });
        } else {
            navigator.mediaSession.setActionHandler('nexttrack', null);
        }

        if (!this.is_first_music()) {
            navigator.mediaSession.setActionHandler('previoustrack', () => {
                this.prev_track();
            });
        } else {
            navigator.mediaSession.setActionHandler('previoustrack', null);
        }

        navigator.mediaSession.setActionHandler('seekto', (ev) => {
            if (ev.seekTime != null && this.current_playback_info != null) {
                this.seek(
                    this.current_playback_info.starts_from_msec / 1000 +
                        ev.seekTime
                );
            }
        });
    }

    play_music(musicId: string) {
        const audioPlayer = document.getElementById(
            PLAYER_HTML_ID
        ) as HTMLAudioElement;
        if (audioPlayer == null) {
            return;
        }

        audioPlayer.src = '/musics/' + musicId + '.m3u8';
        audioPlayer.play();

        fetch('/musics/' + musicId + '.m3u8')
            .then((m3u8) => m3u8.text())
            .then((content) => {
                console.log('start playing music');
                const lines = content.split(/\r\n|\n/);
                let total_seconds = 0;
                for (const line of lines) {
                    if (line.startsWith('#EXTINF')) {
                        const second = Number(
                            line.split(':')[1]?.split(',')[0] as string
                        );
                        total_seconds += second;
                    }
                }

                const playback_info: PlaybackInfo = {
                    music_id: '',
                    starts_from_msec: 0,
                    duration_msec: 0,
                };
                playback_info.music_id = musicId;
                playback_info.starts_from_msec = 0;
                playback_info.duration_msec =
                    (Math.round(total_seconds * 10) / 10) * 1000;

                this.playback_infos.splice(0); // 配列の要素を全削除
                this.playback_infos.push(playback_info);
            });
    }

    play_playList(playList: PlayList, is_random: boolean) {
        const audioPlayer = document.getElementById(
            PLAYER_HTML_ID
        ) as HTMLAudioElement;
        if (audioPlayer == null) {
            return;
        }

        const seed = Math.ceil(Math.random() * Number.MAX_SAFE_INTEGER);

        const url = is_random
            ? '/playlists/random-' + seed + '-' + playList.id + '.m3u8'
            : '/playlists/' + playList.id + '.m3u8';
        audioPlayer.src = url;
        audioPlayer.play();
        fetch(url)
            .then((response) => response.text())
            .then((content) => {
                const lines = content.split(/\r\n|\n/);
                this.playback_infos.splice(0); // 配列の全要素削除
                let total_duration_msec = 0;
                for (const line of lines) {
                    if (!line.startsWith('#EXT-X-DATERANGE')) {
                        continue;
                    }
                    const playback_info: PlaybackInfo = {
                        music_id: '',
                        starts_from_msec: 0,
                        duration_msec: 0,
                    };
                    // 単にコロンで区切ると時刻情報のコロンでも切られてしまうので、タグ名の一部で切る
                    // タグ名全部を使うと 0 から始まるのか 1 から始まるのかが分かりづらいので、頭を残せるように切る
                    const attributes = line.split('DATERANGE:')[1]?.split(',');
                    if (attributes == null) {
                        continue;
                    }

                    playback_info.starts_from_msec = total_duration_msec;
                    for (const attribute of attributes) {
                        const attribute_pair = attribute.split('=');
                        const tag = attribute_pair[0];
                        const value = attribute_pair[1]?.slice(1, -1); // クォテーションを slice で除去
                        if (tag == null || value == null) {
                            continue;
                        }

                        if (tag == 'X-MUSIC-ID') {
                            playback_info.music_id = value;
                        }

                        if (tag == 'X-DURATION-MSEC') {
                            const duration = Number(value);
                            total_duration_msec += duration;
                            playback_info.duration_msec = duration;
                        }
                    }

                    this.playback_infos.push(playback_info);
                }
            });
    }

    on_audio_update() {
        for (const playback_info of this.playback_infos) {
            const duration_second = playback_info.duration_msec / 1000;
            const start_second = playback_info.starts_from_msec / 1000;
            const end_second = start_second + duration_second;
            if (
                start_second <= this.player.currentTime &&
                this.player.currentTime <= end_second
            ) {
                this.current_playback_info = playback_info;
                const max = String(
                    Math.floor(playback_info.duration_msec / 1000)
                );
                const current = String(this.player.currentTime - start_second);
                Footer.get_instance().update_progress_bar(max, current);

                const music = Database.get_instance().music_table.get(
                    playback_info.music_id
                );
                if (music == null) {
                    return;
                }

                this.change_now_playing_music_id(music.id);

                Footer.get_instance().set_now_playing_music(music);
                Footer.get_instance().change_play_button_state(true);

                break;
            }
        }
    }

    change_now_playing_music_id(new_music_id: string) {
        // 再生中の曲のハイライト切り替え
        const old_elements = document.getElementsByClassName(
            get_music_title_class_name(this.now_playing_music_id)
        );
        for (const old_element of old_elements) {
            (old_element as HTMLElement).dataset.highlighted = 'false';
        }

        this.now_playing_music_id = new_music_id;
        const new_elements = document.getElementsByClassName(
            get_music_title_class_name(this.now_playing_music_id)
        );
        for (const new_element of new_elements) {
            (new_element as HTMLElement).dataset.highlighted = 'true';
        }

        this.set_media_session(new_music_id);
    }

    make_player(): HTMLAudioElement {
        this.player.id = PLAYER_HTML_ID;
        this.player.ontimeupdate = () => {
            if (!this.player.paused) {
                this.on_audio_update();
            }
        };
        this.player.onended = () => {
            Footer.get_instance().move_progress_to_end();
        };

        return this.player;
    }

    seek(time: number) {
        this.player.currentTime = time;
    }
}
