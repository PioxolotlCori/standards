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
   nie JS. Jeśli kiedyś potrzebny jest JS, to plik serwowany z tej samej usługi i `script-src 'self'`.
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

## Kontrola

Test usługi ze stronami sprawdza: `/assets/cori.css` odpowiada 200 z `text/css`, a nagłówek CSP nie zawiera
`unsafe-inline`, a strony nie mają atrybutu `style=`. Przegląd ręczny: zrzut jasny i ciemny, szeroki i wąski ekran.
