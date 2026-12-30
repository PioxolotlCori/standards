# Standard Rusta

[← Dokumentacja](README.md)

Przyjęty w warsztacie K0 (18.12.2026) i sprawdzony na pierwszej usłudze (bot Discorda, `PioxolotlCori/discord`).
Od 18.12.2026 zmienia się tylko przez PR w tym repo. Gotowy punkt startu nowego repo: [template.md](template.md).
Odwołania w nawiasach, np. (02), (05), (07), (11), wskazują dokumenty warsztatowe nowej Cori w folderze `idea/` na komputerze Piotrka (architektura, decyzje, mapa, przewodnik K0).
Bezpieczeństwo, zgodność i obserwowalność są w [09-bezpieczenstwo-i-zgodnosc.md](security.md).

## Zasady nadrzędne

1. **Kontrolę trzyma maszyna, nie człowiek.** Kompilator, clippy, testy, testy mutacyjne, skany i recenzja przez model
   innego dostawcy. Reguła, której nie da się sprawdzić automatycznie, jest wskazówką w `AGENTS.md`, nie regułą.
2. **Najpierw gotowe.** Zanim agent napisze coś sam, szuka utrzymywanej biblioteki albo narzędzia. Własna implementacja
   czegoś, co istnieje, wymaga krótkiego ADR z powodem. Nie wstrzymujemy pracy w oczekiwaniu na zgodę na bibliotekę.
3. **„Nie zmierzono” nie znaczy „zaliczono”.** Język lub plik, którego nic nie mierzy, oblewa sprawdzenie (pomysł z `standard`).
4. **Dług tylko maleje.** Istniejące naruszenia trafiają do bazowej listy, która może się wyłącznie kurczyć.
5. **Bezpiecznie domyślnie.** Bez `unsafe`, bez OpenSSL, bez roota w kontenerze, sekrety nigdy w logach.

## Warstwy standardu

| Warstwa | Dotyczy | Zawartość |
|---|---|---|
| wspólna | każde repo, każdy język | łańcuch dostaw, SBOM, sekrety, skany, markdown, commity, `AGENTS.md`, telemetria, dokumentacja |
| pakiet `rust` | nowe repozytoria Cori i przepisane usługi | ten dokument |
| pakiety `python`, `dotnet` | Forsped do czasu przepisania, stare usługi | tylko warstwa wspólna i natywne narzędzia języka; bez nowych reguł |

## Język i narzędzia

- **Edycja 2024**, kanał stabilny przypięty w `rust-toolchain.toml`. Renovate podnosi wersję co miesiąc,
  agent scala sam po zielonym CI.
- **Każdy obraz kontenera przypięty tagiem i digestem** (`tag@sha256:...`): obrazy bazowe w `Dockerfile`, obrazy
  kroków i usług CI w `.woodpecker/`. Ten sam tag może jutro wskazywać inny obraz, digest nie. Renovate
  (`pinDigests: true` w `renovate.json5`) podbija tag i digest razem, co miesiąc, a łatki bezpieczeństwa obrazu
  przychodzą tą samą drogą.
- **`rustfmt` w ustawieniach domyślnych**, bez pliku konfiguracyjnego (opcje spoza domyślnych wymagają nightly).
- **Bez nightly** w żadnym kroku, który buduje kod produkcyjny.
- **TLS tylko przez `rustls`.** OpenSSL zakazany w `cargo-deny` (mniej podatności, statyczne budowanie).

### Lint: `Cargo.toml` całego workspace'u

Każdy crate dziedziczy ustawienia (`[lints] workspace = true`); własny checker oblewa crate, który tego nie robi.
CI uruchamia `cargo clippy --all-targets --all-features -- -D warnings`, więc każde ostrzeżenie jest błędem.

```toml
[workspace.lints.rust]
unsafe_code = "forbid"
unreachable_pub = "warn"
missing_docs = "warn"            # tylko publiczne API; w crate'ach binarnych wyłączone przez #[expect]

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "warn", priority = -1 }
cognitive_complexity = "warn"
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
print_stdout = "deny"            # wyjście tylko przez tracing
print_stderr = "deny"
exit = "deny"
string_slice = "deny"            # cięcie &str po bajtach pęka na polskich znakach
indexing_slicing = "warn"
let_underscore_must_use = "deny"
allow_attributes = "deny"        # zamiast #[allow] tylko #[expect], które oblewa, gdy przestaje być potrzebne
allow_attributes_without_reason = "deny"
```

### `clippy.toml`: limity

| Limit | Wartość | Dlaczego |
|---|---|---|
| `too-many-lines-threshold` | 60 linii kodu na funkcję | Rust jest gadatliwszy od Pythona (match, obsługa błędów); 50 z `standard` było dla Pythona |
| `cognitive-complexity-threshold` | 15 | domyślnie 25; clippy nie mierzy złożoności cyklomatycznej, więc nie przenosimy 12 z `standard` |
| `too-many-arguments-threshold` | 5 | więcej argumentów oznacza brakującą strukturę |
| `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-print-in-tests`, `allow-indexing-slicing-in-tests` | `true` | testy mogą panikować |

**Rozmiar pliku:** do 400 linii kodu produkcyjnego. Testy jednostkowe leżą w osobnym pliku obok modułu
(`foo/tests.rs`, dołączanym przez `#[cfg(test)] mod tests;`) albo, gdy się rozrosną, w katalogu `foo/tests/`
z podmodułami. Każdy plik testów ma limit 600. Nie trzymamy modułu testów w tym samym pliku co kod, bo wtedy limit
mierzy dwie rzeczy naraz. Pliki generowane są zwolnione, jeśli mają nagłówek `// generated`.

**`forbid(unsafe_code)` a edycja 2024:** `std::env::set_var` i `remove_var` są w edycji 2024 `unsafe`, a `forbid`
nie da się zdjąć nawet w testach. Kod więc nigdy nie czyta zmiennych środowiskowych bezpośrednio: konfiguracja
przyjmuje źródło jako parametr (w produkcji środowisko procesu, w testach mapa w pamięci).

**Feature flagi:** w naszych crate'ach jak najmniej. CI uruchamia clippy dwa razy: na domyślnych i na wszystkich
feature'ach. `#[expect]` dla lintu, który pojawia się tylko przy jednym feature, zapisujemy przez
`#[cfg_attr(feature = "x", expect(...))]`, inaczej jeden z przebiegów obleje.

### Wyłączenia reguł

- `#[expect(lint, reason = "...")]` wolno dodać bez Twojej zgody. Recenzent z innego dostawcy ocenia powód,
  a każde nowe wyłączenie trafia do dziennego podsumowania z licznikiem.
- `unsafe` i zdjęcie `forbid` nie mają wyjątku.
- `#[ignore = "powód, T-NNN"]` dla testu: wolno, z zadaniem naprawy; test ignorowany dłużej niż 14 dni jest w podsumowaniu jako dług.

## Stos bibliotek (katalog startowy)

Jedna biblioteka na jeden cel. Agent dopisuje bibliotekę do katalogu sam, z celem w jednym zdaniu. Druga biblioteka
do tego samego celu wymaga pola `duplicate_of_ok` z powodem. Katalog to zapis, nie bramka.

| Cel | Biblioteka | Uwagi |
|---|---|---|
| async runtime | `tokio` | jedyny runtime; blokujące operacje przez `spawn_blocking` |
| serwer HTTP | `axum` (z `tower`, `tower-http`) | |
| klient HTTP | `reqwest` z `rustls` | |
| baza | `sqlx` (Postgres) | zapytania sprawdzane przy kompilacji, katalog `.sqlx` w repo; migracje `sqlx migrate`; build i clippy w CI z `SQLX_OFFLINE=true`, Postgres tylko w testach |
| szyna | `async-nats` | zawsze za traitem szyny |
| serializacja | `serde`, `serde_json` | |
| kontrakty HTTP | `utoipa` | OpenAPI generowane z kodu |
| schematy zdarzeń | `schemars` | JSON Schema w repo `contracts` |
| błędy w bibliotekach | `thiserror` | publiczne API zwraca typowane błędy |
| błędy w programach | `anyhow` | tylko w `main.rs` i w binarkach |
| konfiguracja | `config` | plik i zmienne środowiskowe; sekrety tylko ze zmiennych lub plików montowanych |
| sekrety w pamięci | `secrecy` | `Debug` i logi pokazują `[REDACTED]` |
| identyfikatory | `uuid` (v7) | uporządkowane w czasie, dobre dla dziennika |
| czas | `time` | `chrono` ma ostrzeżenie RustSec „unmaintained” (RUSTSEC-2026-0543, wykryte 18.12.2026 przez `cargo-deny`); `sqlx` 0.9 nie obsługuje `jiff` |
| telemetria | `tracing`, `tracing-subscriber`, `tracing-opentelemetry`, `opentelemetry-otlp` | eksport OTLP do magazynów Victoria |
| CLI | `clap` | |
| teksty dla ludzi | `fluent` | pliki `locales/pl/*.ftl`; miejsce na `en` od początku, tłumaczenie później |
| testy: uruchamianie | `cargo-nextest` | profil `ci` z raportem JUnit dla `masz check` (szablon od 19.12.2026, O-19 zamknięte) |
| testy: migawki | `insta` | OpenAPI, schematy zdarzeń, odpowiedzi |
| testy: właściwości | `proptest` | strażnik, parsery, filtr danych wrażliwych |
| testy: usługi zewnętrzne | `testcontainers` | Postgres i NATS w testach integracyjnych (Podman przez gniazdo zgodne z Dockerem) |
| testy: atrapa HTTP | `wiremock` | |

| Discord | `twilight` (`twilight-gateway`, `twilight-http`, `twilight-model`, korzenie `rustls-webpki-roots`) | `serenity` 0.12.5 wciąga `rustls` 0.22 z siedmioma podatnościami (18.12.2026) |

## Modułowość

- **Workspace na repo, crate na moduł.** Moduł ma crate kontraktu (`<moduł>-api`: traity, typy, błędy) i crate
  implementacji. Inne moduły zależą wyłącznie od `-api`.
- **Granice sprawdza `cargo-deny`:** każdy crate implementacji jest w `bans` z listą `wrappers`, na której stoi tylko
  binarka składająca proces. Import implementacji z innego modułu oblewa CI bez własnego narzędzia. Testy mogą składać
  dowolne moduły (jak w R1 ze `standard`), więc granice sprawdza osobny przebieg `cargo-deny` z `exclude-dev = true`.
  Podatności i licencje sprawdza przebieg pełny, z zależnościami testowymi, bo te też uruchamiają się na naszych
  maszynach. Do sprawdzenia na bocie w K0, czy to wystarcza i czy lista `wrappers` się nie rozmywa.
- **Widoczność domyślnie `pub(crate)`**; `unreachable_pub` pilnuje, żeby `pub` znaczyło „część kontraktu”.
- **Kontrakt sieciowy tylko na grubych granicach** (jądro ↔ usługi domenowe, węzły, Atlas): implementacja sieciowa,
  test kontraktu i atrapa do testów. Wewnątrz jądra zwykłe traity w pamięci, bez klienta sieciowego.
- **Własny schemat i rola w Postgresie na moduł.** Zapytania tylko w crate'cie modułu; migracje w jego katalogu.
- **Tryb samodzielny** mają tylko usługi za grubą granicą; w jądrze dopiero wtedy, gdy moduł naprawdę wychodzi do osobnego procesu.
- **Kontrakty mają wersję semver**; `cargo-semver-checks` w CI repo `contracts` blokuje niezgłoszoną zmianę łamiącą.
- **Zegar i losowość wstrzykiwane** (trait zegara, `tokio::time::pause` w testach), żeby testy nie czekały i nie migotały.

## Testy

**Testujemy to, co ważne, nie wszystko.** Test istnieje po to, żeby złapać błąd, który by zabolał. Nacisk leży na
testach od końca do końca, które sprawdzają scenariusze ze specyfikacji tak, jak użyje ich człowiek, łącznie
z przeklikaniem frontu. Testów jednostkowych nie piszemy dla prostego kodu łączącego, mapowania pól ani układu ekranu.

| Rodzaj | Obowiązkowy dla | Jak |
|---|---|---|
| od końca do końca (e2e) | każdy scenariusz ze specyfikacji | prawdziwa usługa z Postgresem i NATS w kontenerach; znacznik `// spec: BOT-001.2` (format maszynowni: wymaganie `BOT-001`, scenariusz `.2`) |
| front | każdy ekran ze scenariuszem w specyfikacji | Playwright w TypeScript, w katalogu `e2e/`: przeklikanie ścieżki, zrzuty ekranu do porównania. Jedyny wyjątek od „wszystko w Rust”, bo w Rust nie ma równie dobrego narzędzia |
| strażnika | każda reguła uprawnień | tabela przypadków i `proptest`: żadna kombinacja nie daje więcej, niż pozwala rola (dziecko nie dostanie się do świata Forsped) |
| kontraktu | każdy trait i API między usługami | jeden zestaw na obie implementacje; migawki OpenAPI i schematów zdarzeń w `insta` |
| migracji | każda migracja | od zera do bieżącej i od poprzedniego wydania do bieżącej, na prawdziwym Postgresie |
| jednostkowe | tylko logika krytyczna: dziennik (łańcuch skrótów), filtr danych wrażliwych, parsery, obliczenia | obok modułu, w `tests.rs` albo `tests/` |

- **Każdy test mówi, co łapie:** komentarz `// Defect: ...` (reguła R6 ze `standard`).
- **Bez limitu czasu jako bramki jakości.** Scalanie robi agent, więc PR może czekać na e2e i front tyle, ile trzeba;
  nikt przy tym nie siedzi. Limit czasu na krok (60 minut) jest tylko bezpiecznikiem przeciw zawieszonemu testowi.
- **Etapy potoku:** szybki etap (format, clippy, `cargo-deny`, testy jednostkowe, kilka minut) daje agentowi wynik od
  razu; wolny etap (e2e, front, skany obrazu) działa równolegle na agentach budujących. Scalenie dopiero po obu.
  Długie budowanie (np. aplikacja na Androida, ponad 30 minut na NAS-ie) idzie na agenty budujące z W1, nie na NAS.
- **Testy mutacyjne tylko dla modułów krytycznych:** strażnik, filtr, dziennik, uprawnienia. Moduł oznacza się jako
  krytyczny w manifeście usługi. `cargo-mutants` działa co noc, nie na PR; mutant, który przeżył, trafia do podsumowania
  jako dług. Wspólny `.cargo/mutants.toml` wyklucza makra `tracing`, `Display`, `Debug` i proste konstruktory;
  mutant równoważny agent oznacza `#[mutants::skip]` z powodem.
- **Agent może też poklikać sam:** przy zmianie frontu sprawdza ekran w przeglądarce i dołącza zrzuty do PR.
  Recenzent je ogląda.
- **Bez `sleep` w testach**, bez zależności od sieci zewnętrznej, bez kolejności między testami.
- Pokrycia kodu nie mierzymy jako celu.

## Błędy, logi, panika

- W bibliotekach typowane błędy (`thiserror`), w binarkach `anyhow` z kontekstem (`.context("...")`).
- Panika w kodzie produkcyjnym to błąd. Proces ma hak paniki, który zapisuje ją przez `tracing` i kończy proces,
  a nadzorca (kontener lub węzeł) go restartuje.
- Logi wyłącznie przez `tracing`, ustrukturyzowane, z polami zamiast sklejanych napisów. Dane osobowe i sekrety
  nie trafiają do pól logów (szczegóły w 09).

## Kod i teksty

- Identyfikatory, komentarze i komunikaty logów po angielsku (R5 ze `standard`).
- Teksty dla ludzi poza kodem, w plikach tłumaczeń Fluent. Dziś tylko polski, angielski w planach; checker oblewa
  polskie litery w kodzie poza plikami tłumaczeń i testami.
- Dokumentacja (README, `docs/`, specyfikacje, ADR) po polsku.
- Commity w formacie Conventional Commits. Z nich `git-cliff` składa listę zmian wydania z osobną sekcją `Security`.

## Kontenery

- Budowanie wieloetapowe z `cargo-chef` (pamięć podręczna zależności; na razie bez, odstępstwo O-18), binarka budowana
  przez `cargo auditable build`, więc skaner widzi zależności także w gotowym obrazie (sprawdzone 18.12.2026: 32 crate'y
  Rusta w SBOM obrazu z szablonu, także przy `strip = true`). Narzędzia do budowania pobieramy jako wydane binarki
  z sumą kontrolną, nie przez `cargo install`.
- Obraz wynikowy `distroless/cc` w wariancie `nonroot`, system plików tylko do odczytu, bez powłoki.
- Jeden proces na kontener, `HEALTHCHECK` przez podkomendę binarki (`<usługa> health`), bez curla w obrazie.

## Instalacja do powtórzenia

Każdą instalację Cori ma dać się postawić od zera z dokumentacji, także u brata. Dlatego:

- **Co da się zautomatyzować, robi sama usługa przy starcie i robi to idempotentnie:** migracje bazy, kanały i role
  na Discordzie z pliku konfiguracji instalacji, rejestracja w Atlasie. Drugi start niczego nie psuje ani nie dubluje.
- **Konfiguracja instalacji to jeden plik** (profil): włączone usługi, identyfikatory serwerów i osób z rolami, światy.
  Bez wartości wpisanych w kod.
- **Kroki, których nie da się zautomatyzować** (założenie aplikacji Discorda, kont GitHuba, wpisanie sekretów), mają
  instrukcję krok po kroku w `docs/howto/instalacja.md` repozytorium usługi, z „Stan na” i z pułapkami, na które wpadliśmy.
  Zaczątkiem jest 11-k0-przewodnik.md.
- **Usługa bez instrukcji instalacji nie jest gotowa** (punkt 5 niżej).

## Definicja „gotowe”

Zmiana jest gotowa, gdy:

1. specyfikacja jest zaakceptowana według reguł samodzielności (09 i 05);
2. CI jest zielone: format, clippy, testy (w tym e2e i front), `cargo-deny`, skany, checker standardu, `masz check`;
3. recenzja przez model innego dostawcy niż autor nie zostawiła otwartych uwag;
4. usługa wysyła ślady i metryki, a każda decyzja ma rekord decyzji (09);
5. README, OpenAPI, schematy zdarzeń, karta w Atlasie i `docs/howto/instalacja.md` są aktualne;
6. obraz ma SBOM, a od K1 także podpis;
7. wersja jest wdrożona i widoczna w Atlasie;
8. kryterium „gotowe gdy” z roadmapy jest zmierzone, a wynik zapisany;
9. nowa funkcja ma nazwę na liście licznika użycia ([usage.md](usage.md)).

## Własny checker

Reguły, których nie sprawdza żadne gotowe narzędzie: rozmiar pliku (R2), znaczniki `Defect:` i `spec:` w testach (R6),
dziedziczenie lintów przez każdy crate, polskie litery poza tłumaczeniami (R5), liczniki wyłączeń, bazowa lista długu,
wiek i popularność nowych crate'ów (09). To mały program w Rust w repo `standards`. Markdown (R11) sprawdza gotowe
narzędzie (`markdownlint-cli2`, wybrany w szablonie repo), linki `lychee`.

**Kolejność:** w K0 tylko gotowe narzędzia (`rustfmt`, clippy, `cargo-deny`, `nextest`, Playwright, `masz check`,
lint markdownu). Checker powstaje w K1 jako druga usługa przez maszynownię. Bez tego K0 utonie w budowaniu narzędzi,
zanim bot powie pierwsze słowo.

Ze starego `standard` przechodzą: R2, R3/R4 (przez clippy), R5, R6, R9 (katalog), R10 (skan obrazu), R11, zasada
UNMEASURED i bazowa lista długu. R1 (monolit modułowy) zastępuje model crate'ów i `cargo-deny`. R7 (wyłączenia tylko
za Twoją zgodą) zmienia się w wyłączenia z powodem, ocenione przez recenzenta i widoczne w podsumowaniu, zgodnie z Twoją
decyzją o samodzielności.
