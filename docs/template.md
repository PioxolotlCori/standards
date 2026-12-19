# Szablon repozytorium usługi w Rust

[← Dokumentacja](README.md)

Stan na: 2026-12-19. Szablon leży w [templates/rust-service](../templates/rust-service/) i jest zwykłym,
kompilowalnym crate'em `cori-service-template`. CI tego repo zakłada z niego usługę skryptem i przepuszcza ją przez
format, clippy, testy i `cargo-deny`, więc szablon nie może się zepsuć niezauważony. Powstał z pierwszej usługi
(`PioxolotlCori/discord`); sprawdzony na repo próbnym `PioxolotlCori/template-trial`.

## Co daje

| Plik | Po co | Standard |
|---|---|---|
| `Cargo.toml` | workspace z lintami jako błędami; crate dziedziczy `[lints] workspace = true`; `panic = "abort"` w wydaniu | [rust.md](rust.md), „Lint” |
| `clippy.toml`, `rust-toolchain.toml` | limity funkcji i złożoności; przypięty Rust | [rust.md](rust.md) |
| `deny.toml` | podatności, licencje, źródła, zakaz OpenSSL | [security.md](security.md) |
| `src/config.rs` | konfiguracja ze źródła nazwanych wartości (bez `set_var`, które w edycji 2024 jest `unsafe`) | [rust.md](rust.md), „`forbid(unsafe_code)`” |
| `src/health.rs`, `src/main.rs` | logi JSON przez `tracing`, hak paniki, SIGTERM, podkomenda `health` i plik bicia serca | [rust.md](rust.md), „Błędy, logi, panika”, „Kontenery” |
| `tests/docs.rs` | każdy scenariusz specyfikacji ma test albo dopisek „akceptacja ręczna”; `docs/baza.md` opisuje każdą kolumnę migracji | definicja „gotowe”, mapa danych RODO |
| `tests/process.rs` | wzór testu od końca do końca: prawdziwa binarka uruchomiona jak w kontenerze, czekanie na wiersz logu zamiast `sleep` | [rust.md](rust.md), „Testy” |
| `Dockerfile` | `cargo auditable build` (crate'y Rusta widoczne w SBOM obrazu), distroless `nonroot`, `HEALTHCHECK` przez binarkę | [rust.md](rust.md), „Kontenery” |
| `.woodpecker.yaml` | format, clippy ×2, testy, `cargo-deny` z gotowej binarki, markdown, `gitleaks`, `trivy`; binarka wydania w kroku `build`, obraz tylko ją kopiuje (`BINARY_FROM=prebuilt`); w PR obraz bez wypychania tylko przy zmianie przepisu obrazu, na `main` obraz, skan i SBOM | [security.md](security.md) |
| `docs/` | `spec.md`, `arch.md`, `adr/`, `howto/instalacja.md`, `roadmapa.md` (układ maszynowni) | definicja „gotowe”, punkt 5 |
| `AGENTS.md`, `README.md`, `SECURITY.md`, `CHANGELOG.md`, `service.app.yaml`, `renovate.json5` | zasady dla agentów, opis, zgłaszanie podatności, lista zmian z `git-cliff`, manifest dla Atlasa, aktualizacje | |

## Nowe repo krok po kroku

Wszystko robi agent kontem `PioxolotlCori`; człowiek jest potrzebny tylko przy sekretach.

1. **Repo na GitHubie:** `gh repo create PioxolotlCori/<nazwa> --private --description "..."`.
   Od razu dostęp dla Piotrka z prawem zapisu (zaproszenie, decyzja Piotrka z 19.12.2026, bez pytania):
   `gh api -X PUT repos/PioxolotlCori/<nazwa>/collaborators/Pioxolotl -f permission=push`.
2. **Pierwszy commit na `main`** bez kodu (sam README), zanim Woodpecker zobaczy repo, żeby pierwszy potok był od razu
   potokiem PR. W klonie ustaw pomocnika haseł `gh` lokalnie (git globalnie używa konta `Pioxolotl`):
   `git config credential.https://github.com.helper ""` i
   `git config --add credential.https://github.com.helper "!'C:/Program Files/GitHub CLI/gh.exe' auth git-credential"`.
3. **Włączenie w Woodpeckerze przez API** (token konta `PioxolotlCori` w `~/.config/cori/woodpecker-token`):
   `POST /api/repos?forge_remote_id=<id repo z gh api>`, potem `PATCH /api/repos/<id>` z `{"timeout": 60}`
   (domyślne 30 min nie wystarcza na pełny potok z obrazem na `nas-vm`). Klikanie w panelu nie jest potrzebne.
4. **Kod z szablonu:** `templates/new-service.sh <nazwa> <PREFIKS> <katalog>`, np. `new-service.sh kernel KRN ../kernel`.
   Skrypt podmienia nazwę crate'a (`cori-<nazwa>`), obrazu, repo, prefiks scenariuszy i datę „Stan na”.
5. **Uzupełnienie:** cel w `docs/spec.md`, `README.md`, `service.app.yaml`; scenariusze `SVC-1.x` z szablonu zostają.
6. **Kontrole lokalne** z `README.md` nowego repo, potem gałąź, PR i zielony potok.
7. **Sekret `ghcr_token`** jest potrzebny dopiero potokowi na `main` (wypchnięcie obrazu). Docelowo jeden sekret
   organizacji `PioxolotlCori` w Woodpeckerze dla wszystkich repo (odstępstwo O-17); wpisuje go człowiek.
8. **Webhook `status` do deployera**, gdy usługa ma wpis `images` w `deployer.yaml` InfraAutomation (wdrożenie obrazu):
   zielone CI na `main` wdraża od razu, bez czekania na polling deployera (do godziny). Deployer nie sprawdza podpisu
   `status` i nie czyta treści (to tylko sygnał „sprawdź rejestr”), ale sekret musi być ustawiony, bo bez nagłówka
   podpisu Traefik zwraca 404; sekret jest losowy i nigdzie nie zapisany:

   ```sh
   gh api -X POST repos/PioxolotlCori/<nazwa>/hooks -f name=web -F active=true -f 'events[]=status' \
     -f config[url]=https://deploy.maszlanka.pl/hooks/github -f config[content_type]=json \
     -f "config[secret]=$(python -c 'import secrets; print(secrets.token_hex(32))')"
   ```

   Sprawdzenie: w `gh api repos/PioxolotlCori/<nazwa>/hooks/<id>/deliveries` zdarzenia `status` mają kod 202
   (`ping` dostaje 401, bo jest podpisany nieznanym deployerowi sekretem; to oczekiwane).

## Pamięć podręczna kompilacji

`nas-vm` ma w sumie 2 vCPU (limit 2 CPU i 3 GiB na krok), więc zysk daje tylko mniej kompilacji. Bot ma pamięć
podręczną w nazwanych wolumenach Dockera; potok `main` spadł z 28 do 9,4 min (18.12.2026). Szablon jej nie włącza,
bo wolumeny wymagają ustawienia repo „trusted volumes” w Woodpeckerze, a to zmiana uprawnień: decyzja Piotrka dla
każdego repo (ryzyko: potok może zamontować dowolną ścieżkę `nas-vm`, także gniazdo Dockera). Po zgodzie:
`PATCH /api/repos/<id>` z `{"trusted": {"volumes": true}}` i w `.woodpecker.yaml` kroków `check` i `build`
wolumeny `cori-ci-<repo>-registry:/usr/local/cargo/registry` i `cori-ci-<repo>-target:/cache/target` oraz
`CARGO_TARGET_DIR: /cache/target` (wzór: `PioxolotlCori/discord`).

## Czego szablon nie ma i jak to dołożyć

| Potrzeba | Jak | Wzór |
|---|---|---|
| Postgres | `sqlx` z `tls-rustls`, migracje w `migrations/`, `docs/baza.md`; w CI blok `services: postgres` i testy z bazą za feature `pg-tests` (`CORI_TEST_DATABASE_URL`) | `PioxolotlCori/discord` |
| ślady OTLP | eksporter `opentelemetry-otlp` za zmienną `OTEL_EXPORTER_OTLP_ENDPOINT` (bez niej wyłączony), połączenie w manifeście; metryki dopiero w K2 | `PioxolotlCori/discord` (`src/telemetry`) |
| API HTTP | `axum`, kontrakt `utoipa`, migawka OpenAPI w `insta` | [rust.md](rust.md), katalog bibliotek |
| teksty dla ludzi | pliki poza kodem (`texts/`, potem Fluent `locales/pl/`) | `PioxolotlCori/discord` |

## Jak zmieniać szablon

Zmiana szablonu idzie przez PR w tym repo; krok `template` w [.woodpecker.yaml](../.woodpecker.yaml) zakłada z niego
usługę i sprawdza ją tak jak CI usługi (bez obrazu). Zmiana, która dotyka obrazu albo potoku, wymaga też przebiegu na
repo próbnym `PioxolotlCori/template-trial` (wygenerować ponownie, PR, zielony potok). Wersje narzędzi z sumą
kontrolną (`cargo-deny`, `cargo-auditable`) podnosi się ręcznie razem z sumą z wydania na GitHubie.
