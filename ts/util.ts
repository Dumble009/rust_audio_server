// 複数のファイルから使われているが、まとめるほどではない雑多な機能を置く所 (リファクタした方がいいかも)

export function get_thumbnail_url(music_id: string): string {
    return './thumbnails/' + music_id;
}

export function make_patched_thumbnail(
    thumbnail_holder: HTMLDivElement,
    music_ids: string[]
) {
    for (const music_id of music_ids) {
        const thumbnail_piece = document.createElement(
            'img'
        ) as HTMLImageElement;

        thumbnail_piece.src = get_thumbnail_url(music_id);
        thumbnail_piece.classList.add('w-full');
        thumbnail_piece.classList.add('h-full');
        thumbnail_holder.appendChild(thumbnail_piece);
    }
}
