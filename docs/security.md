# Bezpieczeństwo, zgodność i obserwowalność

[← Dokumentacja](README.md)

Projekt z warsztatu K0, 18.12.2026. Dotyczy wszystkich repozytoriów `PioxolotlCori`, a warstwa wspólna także
oprogramowania dla Forsped w .NET i Pythonie. Standard kodu jest w [08-standard-rust.md](rust.md).

## Cel

- **Forsped** ma zacząć sprzedawać system jako SaaS. Na pytanie klienta o bezpieczeństwo odpowiadamy gotową teczką,
  a nie tygodniem kompletowania dowodów.
- **Cori** może kiedyś trafić do brata albo na sprzedaż jako instalacja, czyli jako produkt.
- **Dom:** chcesz wiedzieć, że coś jest podatne albo źle ustawione, zanim to się zemści.

Zasada: **wszystko, o co może zapytać audytor, powstaje samo jako produkt uboczny pracy.** Raport jest generowany, nie pisany.
Zgłoszeń do urzędów nic nie wysyła automatycznie: Cori przygotowuje projekt, wysyłasz Ty.

## Co nas dotyczy

Ocena robocza, nie porada prawna. Do potwierdzenia, zanim Forsped zacznie sprzedawać.

| Akt | Kiedy dotyczy | Co z niego bierzemy już teraz |
|---|---|---|
| **CRA** (rozp. 2024/2847) | produkty z elementami cyfrowymi wprowadzane na rynek. Czysty SaaS jest zwykle poza zakresem, ale elementy instalowane u klienta (agent, aplikacja, obraz do uruchomienia u siebie) już nie. Cori sprzedawana jako instalacja byłaby produktem. Zgłaszanie podatności od 11.09.2026, całość od 11.12.2027 | wymagania z załącznika I: bezpieczeństwo domyślne, SBOM, obsługa podatności, aktualizacje, zgłaszanie w 24 h / 72 h / 14 dni |
| **NIS2** (w Polsce przez ustawę o KSC) | podmioty kluczowe i ważne; małego dostawcę SaaS zwykle pośrednio, przez wymagania klientów wobec łańcucha dostaw (art. 21) | lista środków z art. 21 jako struktura teczki audytowej |
| **RODO** | rodzina: wyłączenie domowe (art. 2 ust. 2 lit. c). Osoby z zewnątrz: namiastka. SaaS Forsped: podmiot przetwarzający dane klientów Forsped | rejestr dostępu do danych osób spoza rodziny, eksport i usunięcie osoby, minimalizacja, rejestr czynności dla SaaS |
| **AI Act** | użytek osobisty jest poza zakresem; przy sprzedaży obowiązki przejrzystości (art. 50) | Cori mówi, że jest AI, gdy rozmawia z kimś spoza rodziny |

## Gdzie co mieszka

| Miejsce | Zawartość | Dlaczego tam |
|---|---|---|
| `standards` | reguły i szablony CI, macierz wymagań, polityki (kryptografia, podatności, kopie) | stałe, sprawdzane przy każdym buildzie |
| maszynownia | model zagrożeń w specyfikacji przy wyższym ryzyku, wymagania bezpieczeństwa jako scenariusze z testami, dokumentacja techniczna z artefaktów zmiany | działa przy każdej zmianie |
| strażnik zgodności (usługa w warstwie nadzoru) | nocne skany tego, co działa, terminy napraw, podsumowania, projekty zgłoszeń, teczka audytowa | podatność pojawia się, nawet gdy nikt nie zmienia kodu |

## Macierz: wymaganie, mechanizm, dowód

| Wymaganie | Mechanizm | Dowód dla audytora |
|---|---|---|
| brak znanych podatności przy wydaniu (CRA I.1) | `cargo-deny`, `osv-scanner` dla .NET i Pythona, `trivy` na obrazie; bramka oblewa poprawialne HIGH i CRITICAL | raport skanu dołączony do wydania |
| bezpieczna konfiguracja domyślna | obraz bez roota i powłoki, tylko do odczytu; `trivy config` na Dockerfile i plikach wdrożenia | raport konfiguracji |
| kontrola dostępu | strażnik, role, tożsamość podmiotów; testy strażnika | testy i wpisy w dzienniku |
| poufność i integralność | TLS wszędzie (`rustls`), szyfrowane kopie, podpisane obrazy (`cosign`), łańcuch skrótów w dzienniku | konfiguracja, weryfikacja podpisu, raport spójności dziennika |
| minimalizacja danych | klasy danych, filtr danych wrażliwych, retencja | polityka retencji i log jej wykonania |
| dostępność i odporność | kontrole zdrowia, kopie z automatycznym testem odtworzenia co miesiąc, Gatus z zewnątrz | wynik ostatniego testu odtworzenia |
| ograniczona powierzchnia ataku | jedno wejście z zewnątrz (brama za tunelem Cloudflare), sieć domyślnie zamknięta, obrazy distroless | lista otwartych portów z Atlasu |
| rejestrowanie zdarzeń bezpieczeństwa | dziennik audytu | wyciąg z dziennika |
| aktualizacje bezpieczeństwa | Renovate, automatyczne scalanie po zielonym CI; od K1 węzeł albo wdrożenie sprawdza podpis przed uruchomieniem (ważne zwłaszcza dla instalacji brata, która pobiera wydania z zewnątrz) | historia wydań |
| SBOM (CRA II.1) | `trivy` generuje CycloneDX z obrazu (czyta `cargo auditable`), SBOM dołączony do obrazu jako atestacja | SBOM każdego wydania |
| usuwanie podatności bez zwłoki | terminy: aktywnie wykorzystywana natychmiast, krytyczna 7 dni, wysoka 30, średnia 90; nocne skany SBOM-ów tego, co działa. Skaner podaje tylko wagę (CVSS), więc „aktywnie wykorzystywana” rozstrzyga porównanie z katalogiem CISA KEV i z listą wykorzystywanych podatności w europejskiej bazie EUVD (ENISA); EPSS ustala kolejność reszty | rejestr podatności z datami i źródłem oceny |
| oznaczenie, że podatność nas nie dotyczy | OpenVEX z uzasadnieniem, z datą ważności | pliki VEX w repo |
| regularne testy | CI, mutanty, nocne skany, kwartalny przegląd bezpieczeństwa przez model | raporty |
| ujawnianie naprawionych podatności, kontakt | sekcja `Security` w liście zmian, `SECURITY.md`, `security.txt` na publicznych domenach | pliki w repo i na stronie |
| zgłaszanie w 24 h / 72 h / 14 dni | strażnik zgodności liczy czas od wykrycia i przygotowuje projekt zgłoszenia na platformę ENISA | rejestr incydentów |
| dokumentacja techniczna, okres wsparcia | generowana z repo: specyfikacje, architektura, SBOM, wyniki testów; okres wsparcia w manifeście usługi | paczka dokumentacji wydania |
| łańcuch dostaw (NIS2 art. 21) | `cargo-deny` (źródła, licencje), obrazy przypięte digestem i podbijane przez Renovate, rejestr dostawców zewnętrznych (modele AI, chmura, GitHub) z klasą danych, które dostają | rejestr dostawców |
| ciągłość działania | kopie poza domem (serwer brata), test odtworzenia | wyniki testów |
| kryptografia | polityka: TLS 1.3, `age` i `sops` dla sekretów, rotacja kluczy przy odejściu urządzenia | polityka i dziennik rotacji |
| zasoby i dostęp | Atlas zna każdą maszynę, usługę i wersję; comiesięczna kontrola 2FA na kontach (GitHub, Cloudflare, Discord) tam, gdzie pozwala API | inwentarz z Atlasu |
| ocena skuteczności | raport miesięczny strażnika zgodności | archiwum raportów |

Licencje zależności: dozwolone MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, Unicode-3.0,
Unicode-DFS-2016, MPL-2.0, BSL-1.0, CC0-1.0, Unlicense, CDLA-Permissive-2.0 (używa jej `webpki-roots` z ekosystemu
`rustls`). Kryptograficzny backend `rustls` może wnieść jeszcze licencję OpenSSL; ostateczną listę ustala pierwsze
`cargo deny check licenses` na bocie, a każda nowa licencja trafia do podsumowania. GPL, AGPL, SSPL i BUSL (Business
Source License, nie mylić z BSL-1.0) są zakazane, żeby nic nie przeszkodziło w późniejszej sprzedaży. Nasz kod jest
prywatny, z zastrzeżonymi prawami.

Nowa biblioteka nie czeka na Twoją zgodę. Automat sprawdza za to, czy crate jest starszy niż 90 dni i ma sensowną
liczbę pobrań, albo czy pochodzi od znanego wydawcy. `cargo-deny` tego nie umie, więc robi to własny checker (K1):
pyta API crates.io tylko o crate'y nowe w diffie, z pamięcią podręczną i w granicach zasad crates.io dla automatów
(jedno zapytanie na sekundę). Jeśli crate nie spełnia warunków, recenzent musi uzasadnić wybór, a pozycja trafia do
podsumowania. Tak łapiemy podszywanie się pod nazwy popularnych crate'ów, nie blokując pracy.

## Co wolno wysłać do modelu

Filtr danych wrażliwych (02) stoi przed każdym wywołaniem modelu, nie tylko przed telemetrią. O tym, co przejdzie,
decyduje klasa danych i dostawca, nie model ani prompt:

| Klasa danych | Dokąd wolno |
|---|---|
| publiczne, kod bez danych klientów | każdy dostawca z tabeli routingu |
| rodzina | dostawcy bez trenowania na danych; dziś subskrypcja Claude z wyłączonym trenowaniem (odstępstwo O-10 w [10](deviations.md)), docelowo komercyjne API z umową powierzenia |
| osoby spoza rodziny | jak rodzina, po zamaskowaniu identyfikatorów (PESEL, telefon, adres, IBAN) |
| dane osobowe klientów Forsped (SaaS) | tylko dostawca wpisany do rejestru dostawców z umową podpowierzenia i potwierdzonym zerowym albo krótkim przechowywaniem danych; inaczej blokada |
| sekrety | nigdzie; filtr blokuje wywołanie |
| Asseco | tylko dostawcy dozwoleni w świecie Asseco (02) |

Rejestr dostawców zapisuje przy każdym dostawcy: umowę powierzenia, czas przechowywania danych, region, datę przeglądu.
Strażnik czyta go przy każdym wywołaniu, więc wycofanie dostawcy to zmiana jednego wiersza.

## Strażnik zgodności

Usługa w warstwie nadzoru. Ciężkie skany uruchamia na agentach budujących, nie na NAS-ie.

| Kiedy | Co robi |
|---|---|
| co noc | `trivy sbom` na SBOM-ach wydań, które naprawdę działają (lista z Atlasu); nowe podatności do rejestru z terminem |
| co noc | sprawdza dryf: repo bez przypiętego standardu, wydanie bez SBOM lub podpisu, przekroczony termin naprawy, test ignorowany ponad 14 dni |
| co tydzień | raport „co robimy źle”: dryf, dług, nowe wyłączenia reguł, biblioteki z ostrzeżeniem |
| co miesiąc | teczka audytowa: macierz z aktualnymi dowodami, wynik testu odtworzenia, inwentarz, rejestry |
| od razu | aktywnie wykorzystywana podatność w czymś, co działa, albo incydent: powiadomienie natychmiastowe, zegar 24 h, projekt zgłoszenia |

Do czasu jądra (K1) to zadania cron Woodpeckera, które piszą na kanał Discorda przez webhook. Potem przechodzą do usługi.

## Obserwowalność i wyjaśnialność

Trzy strumienie, każdy z innymi zasadami:

| Strumień | Co zawiera | Przechowywanie | Dane osobowe |
|---|---|---|---|
| **telemetria** | ślady, metryki, logi techniczne (OpenTelemetry → VictoriaTraces, VictoriaMetrics, VictoriaLogs) | próbkowane, krótko (30 dni) | nie: filtr przed eksportem |
| **audyt** | każda wiadomość, zgoda, akcja, dostęp do danych osobowych; kto, w jakiej roli, jakim kanałem, kiedy | pełny, długo, bez możliwości poprawiania | tak, w obrębie świata |
| **rekordy decyzji** | wejście, kontekst, reguła strażnika, która zadziałała, model, wersja i skrót szablonu promptu, wynik, alternatywy | jak audyt | tak, w obrębie świata |

- **Wspólne identyfikatory:** `trace_id` (W3C trace context, przenoszony w nagłówkach NATS i HTTP), `correlation_id`
  (rozmowa lub zlecenie), `causation_id` (zdarzenie, które to wywołało), `actor_id`, `world`. „Dlaczego?” to przejście
  po `causation_id` wstecz; z każdego rekordu da się przeskoczyć do śladu w telemetrii.
- **Wywołania modeli** opisane atrybutami OpenTelemetry `gen_ai.*`: dostawca, model, tokeny, koszt, czas. Pełny prompt
  i odpowiedź są w dzienniku, nie w telemetrii.
- **Dziennika nie da się poprawić niezauważenie:** każdy wpis zawiera skrót poprzedniego, a raz na dobę podpisany punkt
  kontrolny trafia na serwer brata. Strażnik zgodności sprawdza spójność łańcucha co noc.
- **Łańcuch skrótów a usunięcie osoby.** Łańcuch obejmuje kopertę wpisu (identyfikatory, czas, typ, podmiot) i skrót
  treści, nie samą treść. Skrót liczony jest z losową solą zapisaną razem z treścią: `H(sól || treść)`. Usunięcie osoby
  zastępuje treść wpisów, które jej dotyczą (wiadomo które, z tabeli wzmianek), zaślepką i kasuje sól. Łańcuch nadal
  się zgadza, a skrótu nie da się już porównać ze zgadywaną treścią. Samo usunięcie jest nowym wpisem w dzienniku: kto,
  kiedy, ile wpisów. Wybrane zamiast szyfrowania kluczem na osobę, bo jedna wiadomość często wspomina kilka osób,
  a zarządzanie kluczami per osoba jest dużo trudniejsze.
- **Od pierwszego dnia:** bot z K0 ma już łańcuch skrótów i `trace_id`. Kosztuje to kilkadziesiąt linii, a dopisanie
  tego później oznaczałoby historię bez dowodu spójności.

## Osoby, byty i dane osobowe

Dwa różne pojęcia, które łatwo pomylić:

| Pojęcie | Co to jest | Przykłady |
|---|---|---|
| **podmiot** (aktor) | ktoś lub coś, co działa w systemie i ma uprawnienia; ma tożsamości (konto Discorda, klucz urządzenia), role i światy | Ty, żona, dzieci, Cori, węzeł, agent, robot, usługa, instalacja brata, instalacja Asseco |
| **encja** (wiedza) | ktoś lub coś, o czym Cori wie | domownik, znajomy, kolega dziecka, firma, miejsce, zwierzę |

- Domownik jest jednocześnie podmiotem i encją, powiązanymi ze sobą. Robot jest podmiotem z własnymi uprawnieniami.
  Poznana osoba jest encją bez konta, dopóki ktoś jej nie zaprosi jako gościa.
- **Zaczątek grafu w Postgresie:** `encja`, `relacja` (typ, źródło, pewność, stan: propozycja lub potwierdzona),
  `wzmianka` (encja ↔ zdarzenie w dzienniku). Zapytania o sąsiedztwo rekurencyjnym CTE; osobna baza grafowa dopiero,
  gdy to przestanie wystarczać.
- **Encje należą do świata.** Encja ze świata Forsped nie istnieje w świecie domu. Między światami łączy się tylko podmiot (Ty).
- **Osoby spoza rodziny, czyli namiastka RODO:**
  - każda encja osoby ma źródło (zdarzenie, z którego powstała), datę i klasę (`rodzina`, `zewnętrzna`);
  - każdy odczyt encji zewnętrznej trafia do rejestru dostępu: kto (podmiot), po co (`correlation_id`), kiedy;
  - eksport i usunięcie wszystkiego o osobie jedną komendą (wymaganie K3 już to mówi);
  - szczególnych kategorii danych (zdrowie, poglądy, wyznanie) o osobach z zewnątrz nie zapisujemy; filtr je odrzuca;
  - dane rodziny pomijamy w rejestrze dostępu, bo wyłączenie domowe.

## Dane Forsped

Pracę dla Forsped wykonuje Cori. Teraz rozwija aplikację, w przyszłości także utrzymuje SaaS.

- **Danych Forsped nie ma w domu.** Świat Forsped w instalacji domowej zna kod, specyfikacje, zlecenia i rozmowy o nich.
  Ma osobną bazę (nie tylko schemat) i osobne klucze.
- **Agenci pracują na serwerze deweloperskim Forsped**, który jest węzłem świata Forsped (07). Jest tam stały zestaw
  danych pseudonimizowanych z produkcji, więc praca idzie na danych zbliżonych do prawdziwych.
- **Pseudonimizacja po stronie klienta:** zadanie uruchamiane na replice (nie na produkcji), wdrożone jak każde wydanie.
  Klucz pseudonimizacji nie opuszcza replik. Odświeżenie zestawu na serwerze deweloperskim zastępuje poprzedni
  i ma wpis w dzienniku.
- **Dane pseudonimizowane to nadal dane osobowe** (motyw 26 RODO). Serwer deweloperski traktujemy więc jako miejsce
  z danymi osobowymi: rejestr dostępu, zakaz kopiowania do domu, a fragmenty danych w promptach agentów podlegają
  bramce z sekcji „Co wolno wysłać do modelu”.
- **Plan subskrypcji ma znaczenie.** Agenci na serwerze deweloperskim czytają te dane i wklejają ich fragmenty do
  promptów. Plany konsumenckie (Claude Pro i Max, darmowe plany innych dostawców) mają inne zasady trenowania
  i przechowywania danych niż API na warunkach komercyjnych. Rejestr dostawców zapisuje więc plan, nie tylko dostawcę.
  Dla pracy na danych Forsped trzeba mieć wyłączone trenowanie na danych albo użyć planu komercyjnego.
- Przy SaaS: rejestr kategorii czynności przetwarzania (art. 30 ust. 2), umowa powierzenia, zgłoszenie naruszenia
  do administratora bez zbędnej zwłoki. Szablony w `standards`, wypełnia Cori.

## Kolejność wdrażania

| Krok | Co wchodzi |
|---|---|
| K0 | szablon CI: `cargo-deny`, `gitleaks`, `trivy` (obraz, konfiguracja, SBOM), Renovate, `SECURITY.md`; nocny skan działających wydań z porównaniem z KEV przez cron Woodpeckera; telemetria i łańcuch skrótów w bocie |
| K1 | podpis obrazów (`cosign`) i jego weryfikacja przy wdrożeniu, rekordy decyzji, podpisany punkt kontrolny dziennika, strażnik zgodności jako usługa, własny checker, test odtworzenia kopii |
| K2 | podmioty, role, rejestr dostępu do danych osobowych |
| K3 | encje, relacje, wzmianki; eksport i usunięcie osoby |
| P1 | pseudonimizacja Forsped, teczka audytowa dla klienta, szablony RODO dla SaaS |
