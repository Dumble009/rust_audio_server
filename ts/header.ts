import { HEADER_FOOTER_COLOR } from './colors';
import { show_albums, show_favorites } from './screen_transition';
import { Search } from './search';
import type { SearchResult } from './base_types';
import { switch_search_result_and_main_list } from './screen_transition';
const HEADER_HTML_ID = 'header';

export class Header {
    header: HTMLDivElement = document.createElement('div');
    private static instance: Header = new Header();

    static get_instance(): Header {
        return Header.instance;
    }

    make_header(): HTMLDivElement {
        this.header.id = HEADER_HTML_ID;

        this.header.classList.add('flex');
        this.header.classList.add(HEADER_FOOTER_COLOR);
        this.header.classList.add('fixed');
        this.header.classList.add('top-0');
        this.header.classList.add('items-center');
        this.header.classList.add('sm:h-48');
        this.header.classList.add('lg:h-24');
        this.header.classList.add('w-lvw');
        this.header.classList.add('z-10');

        const show_albums_button = document.createElement(
            'button'
        ) as HTMLButtonElement;
        show_albums_button.textContent = 'Albums';
        show_albums_button.onclick = show_albums;
        show_albums_button.classList.add('outline-5');
        show_albums_button.classList.add('outline-gray-300');
        show_albums_button.classList.add('text-white');
        show_albums_button.classList.add('sm:text-4xl');
        show_albums_button.classList.add('lg:text-base');
        show_albums_button.classList.add('rounded-sm');
        show_albums_button.classList.add('sm:w-48');
        show_albums_button.classList.add('sm:h-32');
        show_albums_button.classList.add('lg:w-24');
        show_albums_button.classList.add('lg:h-16');
        show_albums_button.classList.add('m-8');
        show_albums_button.classList.add('transition');
        show_albums_button.classList.add('hover:bg-gray-800');
        show_albums_button.classList.add('active:scale-90');
        this.header.appendChild(show_albums_button);

        const show_favorites_button = document.createElement(
            'button'
        ) as HTMLButtonElement;
        show_favorites_button.textContent = 'Fav';
        show_favorites_button.onclick = show_favorites;
        show_favorites_button.classList.add('outline-5');
        show_favorites_button.classList.add('outline-gray-300');
        show_favorites_button.classList.add('text-white');
        show_favorites_button.classList.add('sm:text-4xl');
        show_favorites_button.classList.add('lg:text-base');
        show_favorites_button.classList.add('rounded-sm');
        show_favorites_button.classList.add('sm:w-48');
        show_favorites_button.classList.add('sm:h-32');
        show_favorites_button.classList.add('lg:w-24');
        show_favorites_button.classList.add('lg:h-16');
        show_favorites_button.classList.add('m-8');
        show_favorites_button.classList.add('transition');
        show_favorites_button.classList.add('hover:bg-gray-800');
        show_favorites_button.classList.add('active:scale-90');
        this.header.appendChild(show_favorites_button);

        const search_uis = document.createElement('div') as HTMLDivElement;
        search_uis.classList.add('flex');
        search_uis.classList.add('w-128');
        search_uis.classList.add('sm:h-16');
        search_uis.classList.add('lg:h-8');
        search_uis.classList.add('gap-4');
        this.header.appendChild(search_uis);

        const search_icon = document.createElement('img') as HTMLImageElement;
        search_icon.src = '/imgs/search_icon.svg';
        search_icon.classList.add('h-full');
        search_icon.classList.add('aspect-square');
        search_uis.appendChild(search_icon);

        const search_bar = document.createElement('input') as HTMLInputElement;
        search_bar.type = 'search';
        search_bar.id = 'search';
        search_bar.classList.add('w-90');
        search_bar.classList.add('bg-gray-500');
        search_bar.classList.add('rounded-sm');
        search_bar.classList.add('focus:bg-gray-300');
        search_bar.classList.add('sm:text-4xl');
        search_bar.classList.add('lg:text-base');
        search_bar.onkeydown = (e) => {
            if (search_bar.value == '') {
                return;
            }

            if (e.key == 'Enter') {
                fetch('/search/' + search_bar.value)
                    .then((response) => response.json())
                    .then((data) => {
                        const search_result = data as SearchResult;
                        Search.get_instance().show_search_result(search_result);
                    });

                switch_search_result_and_main_list(true);
            }
        };
        search_uis.appendChild(search_bar);

        return this.header;
    }
}
