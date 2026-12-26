# Wygląd stron usług Cori

[← Dokumentacja](README.md)

Stan na: 2026-12-23 (Piotrek: „strona wygląda jak z PRL, ma być nowocześnie i ładnie”). Dotyczy każdej usługi Cori,
która ma strony HTML (zadania, panel rodziny, narzędzia). Wzorcowa implementacja:
[templates/rust-service/assets/cori.css](../templates/rust-service/assets/cori.css), używana przez `cori-tasks`.

## Zasady

1. **Jeden plik CSS, bez frameworka i bez CDN.** Usługa kopiuje `cori.css` bez zmian (własne dodatki idą do osobnego
   małego pliku) i serwuje go sama jako `/assets/cori.css`, wkompilowany przez `include_str!`, z
   `Cache-Control: public, max-age=3600` i `Content-Type: text/css; charset=utf-8`.
2. **Zero zasobów zewnętrznych.** Czcionka systemowa (`system-ui`), ikony to znaki Unicode albo SVG wpisane w HTML.
   Żadnych `url(...)` ani `data:` w CSS.
3. **CSP bez luk:** `default-src 'self'; style-src 'self'; frame-ancestors 'none'`. Nie ma `'unsafe-inline'`, więc
   nie piszemy atrybutów `style="..."` ani skryptów inline; wszystko przez klasy. Ruch (zwijanie) robi `<details>`,
   nie JS. Kiedy wolno JS i jak: sekcja „JavaScript” niżej.
4. **Jasny i ciemny motyw** przez `prefers-color-scheme`, kolory tylko ze zmiennych (`--bg`, `--surface`, `--text`,
   `--muted`, `--border`, `--accent`, `--ok`, `--warn`, `--danger`, `--info`).
5. **Dostępność:** kontrast WCAG AA (tekst 4,5:1), widoczny fokus (`:focus-visible`), cele dotyku min. 44 px,
   `lang="pl"`, tytuły i nagłówki po kolei (`h1` raz na stronę), `aria-current="page"` w menu.
6. **Telefon najpierw:** układ płynny (`max-width: 68rem`), siatka `auto-fit`, tabele w `.table-wrap` z przewijaniem
   poziomym, `<meta name="viewport" content="width=device-width,initial-scale=1">`.
7. **Treść po polsku, prostym językiem.** Daty po polsku (`23.12.2026`), a nie `2026-12-23T10:00:00Z`; stany nazwane
   słowami (`w toku`, nie `doing`); bez skrótów wewnętrznych.
8. **Kolor nigdy sam.** Stan i priorytet to odznaka z tekstem (opcjonalnie znak Unicode), np. `.badge-warn`
   „pilny”. Osoba z zaburzeniem widzenia barw widzi to samo.

## Składniki (klasy)

| Składnik | Klasy | Uwagi |
|---|---|---|
| Górny pasek | `.topbar`, `.topbar-inner`, `.brand`, `.nav`, `.user` | nazwa usługi, menu, kto jest zalogowany i „Wyloguj” albo „Zaloguj” |
| Treść | `.container`, `.page-head`, `.actions`, `.grid`, `.stack`, `.row` | jedna kolumna na telefonie, siatka na szerokim ekranie |
| Karta | `.card`, `.highlight`, `.waiting`, `.proposal` | `.proposal` to wyróżniona propozycja (rekomendacja) |
| Odznaka | `.badge` + `-ok`, `-warn`, `-danger`, `-info`, `-neutral` | zawsze z tekstem |
| Lista i tabela | `.list`, `.table-wrap` + `table` | tabela tylko dla danych tabelarycznych |
| Drzewo | `details.node` + `summary` + `.node-body`, `.counter` | zwijane, bez JS |
| Oś czasu | `.timeline` + `li.t-done`, `.t-open`, `.t-cancelled` | roadmapa, historia |
| Rozmowa | `.thread`, `.msg`, `.msg.mine`, `.msg-head` | notatki, odpowiedzi |
| Formularz | `label` + `input`, `textarea`, `select`, `.filters` | etykieta zawsze widoczna nad polem |
| Przycisk | `button`, `.btn`, `.btn-primary`, `.btn-secondary`, `.btn-danger`, `.btn-link` | jeden główny na widok |
| Komunikat | `.alert-error`, `.alert-ok`, `.alert-info` | błąd mówi, co zrobić dalej |
| Pusty stan | `.empty` | zdanie, co tu będzie i jak to dodać |

## Kolory stanów (umowa)

| Znaczenie | Odznaka |
|---|---|
| zrobione, aktywne, dobre | `badge-ok` |
| czeka, uwaga, wysoki priorytet | `badge-warn` |
| pilne, błąd, anulowane z przyczyny | `badge-danger` |
| w toku, informacja | `badge-info` |
| planowane, niski priorytet, nieistotne | `badge-neutral` |

## HTML w Rust

Tak robią dziś `cori-tasks` i `cori-scheduler` (fakty z kodu, 25.12.2026); to jest zasada dla nowych usług.

1. **Bez biblioteki szablonów.** HTML składa się w Rust z napisów (`format!`, makro `put!` dopisujące do `String`)
   w module `src/html.rs` (wspólne części: `page`, `badge`, `input`, nazwy po polsku) i w `src/web*.rs` (strony).
   Nie ma plików szablonów. Biblioteki szablonów (`askama`, `maud`) nie wprowadzamy bez decyzji; gdyby strony urosły
   ponad to, co da się czytać, wybór biblioteki to osobna zmiana tego dokumentu.
   Wyjątek: publiczne strony `cori-www` używają `maud` (odstępstwo O-22).
2. **Zabezpieczanie ręczne, ale jedną funkcją.** Każda wartość pochodząca z danych (nazwa, opis, notatka, token CSRF,
   także w atrybutach) przechodzi przez `esc()` (`&`, `<`, `>`, `"`, `'`); funkcja ma ten sam kod w obu usługach.
   **Zakaz surowego HTML z danych**: nie ma „bezpiecznego” znacznika ani funkcji, która wstawia tekst bez `esc()`.
   Napisy stałe w kodzie (nazwy klas, `&middot;`) są wpisane na sztywno w `format!`. Test usługi ze stronami wstawia
   `<script>` w nazwie i sprawdza, że w odpowiedzi jest `&lt;script&gt;` (ma go `cori-tasks`, `cori-scheduler` jeszcze nie).
3. **Szkielet strony** (`page` w `html.rs`): `<!doctype html>`, `lang="pl"`, `charset`, `viewport`, `color-scheme`,
   `<title>` w postaci „Tytuł - Nazwa usługi”, `<link rel="stylesheet" href="/assets/cori.css">`, pasek `.topbar`,
   `<main class="container">` z jednym `<h1>`.
4. **CSS** serwuje usługa sama: trasa `/assets/cori.css` z `include_str!("../assets/cori.css")`, `Content-Type:
   text/css; charset=utf-8`, `Cache-Control: public, max-age=3600`, dostępna bez logowania. Plik jest identyczny
   w obu usługach.
5. **Nagłówki** dokłada jedna warstwa (`security_headers` w `src/web.rs`) na każdą odpowiedź: `X-Frame-Options: DENY`
   i `Content-Security-Policy` z zasady 3 powyżej plus `base-uri 'none'; form-action 'self'`. Zapis (POST) sprawdza
   nagłówek `Origin` (`same_origin`); `cori-tasks` dodaje ciasteczko sesji `SameSite=Strict` i nie ma tokenu w formularzach (opis na początku `src/web.rs`),
   a `cori-scheduler` dodatkowo tokenem CSRF z sesji w formularzu wylogowania.
6. **Czego dziś nie ma w jednej z usług** (nie zmieniamy usług tym dokumentem, tylko wyrównujemy przy najbliższej
   zmianie): `cori-scheduler` dodaje `X-Content-Type-Options: nosniff` i domyślnie `Cache-Control: no-store`, a
   `cori-tasks` jeszcze nie; wzorem jest `cori-scheduler`. Menu: `cori-tasks` ma kilka pozycji z `aria-current`,
   `cori-scheduler` jedną stałą pozycję bez `aria-current`.

## JavaScript

JS dopuszczamy dopiero, gdy pierwszy widok go naprawdę potrzebuje (pierwszy będzie Atlas). Żadna usługa dziś go nie ma.

1. **Strona działa bez JS.** JS tylko ulepsza: lista, formularz i odnośniki działają po wyłączeniu skryptów
   (zwykłe `<form>` i `<a>`), a skrypt dodaje np. odświeżanie bez przeładowania. **Wyjątek:** widok, który z natury
   wymaga JS (mapa floty, graf). Taki widok ma wtedy obok tabelę albo listę z tymi samymi danymi (`<noscript>` plus
   tabela w HTML), żeby dało się z niego korzystać czytnikiem i bez skryptów.
2. **Skąd.** Tylko pliki z tej samej usługi (`/assets/<nazwa>.js`, serwowane jak `cori.css`, `Content-Type:
   text/javascript; charset=utf-8`) i `script-src 'self'` w CSP, obok dzisiejszych dyrektyw. Bez skryptów w linii
   (`<script>...</script>`, `onclick=`), bez `eval` i bez CDN. Dane dla skryptu: `fetch` do API tej samej usługi albo
   atrybuty `data-*` ustawione przez `esc()`, nigdy skrypt wygenerowany z danych.
3. **Bez kroku budowania na start.** Czyste moduły ES (`<script type="module" src="/assets/atlas.js">`), bez
   `npm`, bundlera i TypeScriptu w kodzie usługi, wkompilowane przez `include_str!` jak CSS. Krok budowania wymaga
   osobnej decyzji (nowy łańcuch dostaw do skanowania).
4. **Biblioteka zewnętrzna** tylko gdy bez niej się nie da: przypięta do dokładnej wersji, plik skopiowany do repo
   usługi i serwowany z niej, obok pliku z licencją (tylko MIT, BSD, Apache-2.0, ISC jak w `cargo-deny`) i sumą
   SHA-256 w komentarzu albo w `assets/SUMS`; aktualizacja to osobny PR. Biblioteki do mapy lub grafu **nie
   wybieramy teraz**: żadna nie jest oczywista, wybór (i czy wystarczy własny SVG z modułu ES) zapada przy
   projektowaniu mapy floty w `cori-atlas`.
5. **Dostępność.** Wszystko dostępne z klawiatury (kolejność tabulatora, widoczny fokus, `Enter` i `Spacja` na
   przyciskach; żadnych elementów klikanych bez `button`/`a`). Zmiana treści bez przeładowania jest ogłaszana:
   obszar odświeżany ma `aria-live="polite"` (`assertive` tylko dla błędów), a ruch i animacje wyłącza
   `prefers-reduced-motion`. Kolor stanu nadal z tekstem (zasada 8).
6. **Odświeżanie danych.** Zwykły `fetch` do API tej samej usługi (na żądanie albo co kilka sekund z `setTimeout`,
   zatrzymany, gdy karta jest ukryta), albo SSE (`EventSource`), gdy dane naprawdę napływają same. Websockety tylko
   z uzasadnieniem w specyfikacji ekranu. Błąd odświeżenia pokazuje komunikat (`.alert-error`), a nie cichy brak zmian.

## Testy ekranów

Wzór (jeszcze nie istnieje, powstanie przy `cori-atlas`; zob. O-20 w [deviations.md](deviations.md)): katalog `e2e/`
w repo usługi z Playwrightem i jednym plikiem testu na stronę. Test sprawdza: strona ładuje się (200, jeden `h1`,
brak błędów w konsoli), brak naruszeń dostępności i kontrastu (`axe`, jasny i ciemny motyw), strona działa przy
wyłączonym JS, a CSP nie blokuje niczego własnego. Zrzuty ekranu jasny/ciemny, szeroki/wąski. Ogólna zasada testów
frontu: [rust.md](rust.md).

## Kontrola

Test usługi ze stronami sprawdza: `/assets/cori.css` odpowiada 200 z `text/css`, a nagłówek CSP nie zawiera
`unsafe-inline`, a strony nie mają atrybutu `style=`; przy stronach z JS także `script-src 'self'` i brak skryptów w linii. Przegląd ręczny: zrzut jasny i ciemny, szeroki i wąski ekran.
