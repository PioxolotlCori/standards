# Szablon repozytorium usługi w Rust

[← Dokumentacja](README.md)

Stan na: 2026-12-25. Szablon leży w [templates/rust-service](../templates/rust-service/) i jest zwykłym,
kompilowalnym crate'em `cori-service-template`. CI tego repo zakłada z niego usługę skryptem i przepuszcza ją przez
format, clippy, testy (`cargo-nextest` z raportem JUnit i testy dokumentacji) i `cargo-deny`, więc szablon nie może się zepsuć niezauważony. Powstał z pierwszej usługi
(`PioxolotlCori/discord`); sprawdzony na repo próbnym `PioxolotlCori/template-trial`.

## Co daje

| Plik | Po co | Standard |
|---|---|---|
| `Cargo.toml` | workspace z lintami jako błędami; crate dziedziczy `[lints] workspace = true`; `panic = "abort"` w wydaniu | [rust.md](rust.md), „Lint” |
| `clippy.toml`, `rust-toolchain.toml` | limity funkcji i złożoności; przypięty Rust | [rust.md](rust.md) |
| `deny.toml` | podatności, licencje, źródła, zakaz OpenSSL | [security.md](security.md) |
| `src/config.rs` | konfiguracja ze źródła nazwanych wartości (bez `set_var`, które w edycji 2024 jest `unsafe`) | [rust.md](rust.md), „`forbid(unsafe_code)`” |
| `src/health.rs`, `src/main.rs` | logi JSON przez `tracing`, hak paniki, SIGTERM, podkomenda `health` i plik bicia serca | [rust.md](rust.md), „Błędy, logi, panika”, „Kontenery” |
| `tests/docs.rs` | każdy scenariusz z `openspec/specs/` ma test (to samo sprawdza `masz check`: U2 test istnieje, U3 znacznik wskazuje scenariusz, U4 test przeszedł w raporcie JUnit; test w Ruście działa też bez `masz`); test ze znacznikiem `spec:` nie jest `#[ignore]` (N6) i ma asercję (N7 maszynowni); znaczniki tylko w testach; `docs/baza.md` opisuje każdą kolumnę migracji | definicja „gotowe”, mapa danych RODO |
| `tests/process.rs` | wzór testu od końca do końca: prawdziwa binarka uruchomiona jak w kontenerze, czekanie na wiersz logu zamiast `sleep`, SIGTERM przez systemowe `kill` (bez `unsafe`) | [rust.md](rust.md), „Testy” |
| `openspec/`, `.masz/config.toml` | specyfikacja w formacie OpenSpec (wymagania `SVC-NNN`, scenariusze `SVC-NNN.n`) i ustawienia maszynowni z pakietem `rust` | maszynownia, ADR 0004, 0005, 0014 |
| `.config/nextest.toml` | profil `ci` z raportem JUnit (`target/nextest/ci/junit.xml`) dla `masz check` U4 | [rust.md](rust.md), „Testy” |
| `Dockerfile` | `cargo auditable build` (crate'y Rusta widoczne w SBOM obrazu), distroless `nonroot`, `HEALTHCHECK` przez binarkę | [rust.md](rust.md), „Kontenery” |
| `.woodpecker.yaml` | format, clippy ×2, testy przez `cargo-nextest` i testy dokumentacji, `masz check` z wersji maszynowni przypiętej w `.masz/wersje.toml`, krok `wersje` (znacznik „dirty”), `cargo-deny` z gotowej binarki, markdown, `gitleaks`, `trivy`; binarka wydania w kroku `build`, obraz tylko ją kopiuje (`BINARY_FROM=prebuilt`); w PR obraz bez wypychania tylko przy zmianie przepisu obrazu, na `main` obraz, skan i SBOM | [security.md](security.md) |
| `assets/cori.css` | wzorcowy arkusz stylów stron usług (jasny i ciemny motyw, składniki); kopiowany bez zmian, gdy usługa ma strony | [ui.md](ui.md) |
| `docs/` | `arch.md`, `adr/`, `howto/instalacja.md`, `roadmapa.md` (układ maszynowni; specyfikacja w `openspec/`) | definicja „gotowe”, punkt 5 |
| `AGENTS.md`, `README.md`, `SECURITY.md`, `CHANGELOG.md`, `service.app.yaml`, `renovate.json5` | zasady dla agentów, opis, zgłaszanie podatności, lista zmian z `git-cliff`, manifest dla Atlasa (rodzaj `kind: service`; dozwolone: `infra`, `service`, `site`, `tool` ze `schemas/service.app.schema.json` w InfraAutomation), aktualizacje | |

## Nowe repo krok po kroku

Wszystko robi agent kontem `PioxolotlCori`; człowiek jest potrzebny tylko przy sekretach.
Repo, obraz i crate mają tę samą nazwę `cori-<nazwa>`.

**Nazwa jest po angielsku** (decyzja Piotrka z 28.12.2026), jak kod: `cori-tasks`, `cori-learning`. Po polsku jest to, co
widzi rodzina: tytuł strony, treść i adres (`nauka.maszlanka.pl`). Nazwa nie powtarza pojęcia zajętego w innym repo
(`gateway` to brama w jądrze). Wyjątek: `maszynownia`, nazwa przejęta ze starszego repo. Repozytoria przemianowane 28.12
(`cori-learning`, `cori-newsroom`, `cori-tourism`, `cori-inbox`) zachowują dawne nazwy crate'a, stacka i bazy.

Pilnuje tego `new-service.sh`: każde słowo nazwy musi być na liście [name-words.txt](../templates/name-words.txt), inaczej
skrypt nic nie tworzy. Nowe angielskie słowo albo nazwę własną dopisz do listy w PR przed założeniem repo; polskiego nie
dopisuj, zmień nazwę. Nazwy stacków i jednostek sprawdza osobno CI InfraAutomation (`hosts/name-words.yaml`).

1. **Repo na GitHubie:** `gh repo create PioxolotlCori/cori-<nazwa> --private --description "..."`.
   Od razu dostęp dla Piotrka z prawem zapisu (zaproszenie, decyzja Piotrka z 19.12.2026, bez pytania):
   `gh api -X PUT repos/PioxolotlCori/cori-<nazwa>/collaborators/Pioxolotl -f permission=push`.
2. **Pierwszy commit na `main`** bez kodu (sam README), zanim Woodpecker zobaczy repo, żeby pierwszy potok był od razu
   potokiem PR. W klonie ustaw pomocnika haseł `gh` lokalnie (git globalnie używa konta `Pioxolotl`):
   `git config credential.https://github.com.helper ""` i
   `git config --add credential.https://github.com.helper "!'C:/Program Files/GitHub CLI/gh.exe' auth git-credential"`.
3. **Włączenie w Woodpeckerze przez API** (token konta `PioxolotlCori` w `~/.config/cori/woodpecker-token`):
   `POST /api/repos?forge_remote_id=<id repo z gh api>`, potem `PATCH /api/repos/<id>` z `{"timeout": 60}`
   (domyślne 30 min nie wystarcza na pełny potok z obrazem na `nas-vm`). Klikanie w panelu nie jest potrzebne.
   Potem klucz do pobierania kodu: `python templates/ci-clone-key.py PioxolotlCori/cori-<nazwa>`. Skrypt losuje klucz SSH
   tylko do odczytu tego repo, dodaje go na GitHubie (deploy key) i zapisuje w Woodpeckerze jako sekret `clone_ssh_key`.
   Bez niego krok klonowania jest czerwony. Powód: token GitHuba w Woodpeckerze odnawia się co 8 godzin i stary od razu
   przestaje działać, więc potok czekający w kolejce nie mógł pobrać kodu. Wymiana klucza: usuń sekret i deploy key,
   uruchom skrypt ponownie.
4. **Kod z szablonu:** `templates/new-service.sh <nazwa> <PREFIKS> <katalog>`, np.
   `new-service.sh scheduler HRM ../cori-scheduler` (przedrostek `cori-` w `<nazwa>` się nie podwaja).
   Skrypt kopiuje cały szablon (także `openspec/`, `.masz/`, `.config/`) i podmienia nazwę crate'a, obrazu i repo
   (wszędzie `cori-<nazwa>`), prefiks wymagań i scenariuszy oraz datę „Stan”.
5. **Uzupełnienie:** cel w `README.md` i `service.app.yaml` (`kind` zostaje `service`), opis projektu na początku `context` w
   `openspec/config.yaml`; wymagania `SVC-001`-`SVC-003` (życie procesu) z szablonu zostają, własne zdolności usługi
   powstają zmianami OpenSpec (proces maszynowni). Uzupełnij też oba diagramy w `docs/arch.md` (składniki i typowy
   przepływ) według [documentation.md](documentation.md): diagramy z szablonu opisują tylko pustą usługę, a każde
   połączenie z `service.app.yaml` ma być na diagramie (pilnuje `masz check`, reguła L7). Krok `masz` w potoku pobiera maszynownię z GitHuba; dopóki repo
   maszynowni jest prywatne, ten krok nie przejdzie (decyzja: publiczne repo albo token tylko do odczytu).
6. **Kontrole lokalne** z `README.md` nowego repo, potem gałąź, PR i zielony potok.
7. **Sekret `ghcr_token`** jest potrzebny dopiero potokowi na `main` (wypchnięcie obrazu). Jeden sekret
   organizacji `PioxolotlCori` w Woodpeckerze dla wszystkich repo, ustawiany z sops przez jednostkę `woodpecker-secrets` w InfraAutomation (O-17 zamknięte); nowe repo nic nie robi.
8. **Dostęp do paczki w GHCR: nic nie trzeba robić.** Deployer czyta obrazy `ghcr.io/pioxolotlcori/*` kluczem ich
   właściciela (sekrety `GHCR_USER_PIOXOLOTLCORI` i `GHCR_TOKEN_PIOXOLOTLCORI` stacka `deployer`), a właściciel widzi
   wszystkie swoje paczki. Nie potrzeba „Connect repository”, ról w „Manage access” ani konta `PioxolotlHermes`. Po
   pierwszym obrazie na `main` scalasz stack w InfraAutomation.

   Sprawdzenie: raport na `#deploy` bez `403` i `denied`. Błąd podaje, czyim kluczem próbowano: `GHCR_TOKEN` bez
   przyrostka znaczy, że deployer nie ma klucza właściciela obrazu; z przyrostkiem, że token wygasł albo nie ma zakresu
   `read:packages` (InfraAutomation, `docs/deployer.md`, „Obrazy z rejestru”). Obraz innego właściciela wymaga osobnej
   pary sekretów i dwóch linii w `compose.yaml` deployera.
9. **Webhook `status` do deployera**, gdy usługa ma wpis `images` w `deployer.yaml` InfraAutomation (wdrożenie obrazu):
   zielone CI na `main` wdraża od razu, bez czekania na polling deployera (do godziny). Deployer nie sprawdza podpisu
   `status` i nie czyta treści (to tylko sygnał „sprawdź rejestr”), ale sekret musi być ustawiony, bo bez nagłówka
   podpisu Traefik zwraca 404; sekret jest losowy i nigdzie nie zapisany:

   ```sh
   gh api -X POST repos/PioxolotlCori/cori-<nazwa>/hooks -f name=web -F active=true -f 'events[]=status' \
     -f config[url]=https://deploy.maszlanka.pl/hooks/github -f config[content_type]=json \
     -f "config[secret]=$(python -c 'import secrets; print(secrets.token_hex(32))')"
   ```

   Sprawdzenie: w `gh api repos/PioxolotlCori/cori-<nazwa>/hooks/<id>/deliveries` zdarzenia `status` mają kod 202
   (`ping` dostaje 401, bo jest podpisany nieznanym deployerowi sekretem; to oczekiwane).

## Kolejność tagów obrazu wydania

Krok `image` wypycha do GHCR tylko tag `sha-<commit>`. Krok `digest` (regctl, Apache-2.0, przypięty obraz z digestem)
odczytuje raz jego digest do pliku `image.digest`. Skan trivy sprawdza obraz po digeście (`repo@digest`), a dopiero krok
`tag-main` kopiuje ten sam digest do tagu `main` i sprawdza, że `main` wskazuje ten digest. Po digeście, nie po tagu,
żeby nadpisanie tagu `sha-` między skanem a kopią nie dało tagowi `main` obrazu, którego nie przeskanowano. Powód
całości: deployer w InfraAutomation czyta z rejestru digest tagu `main` i wdraża go sam, więc czerwony skan nie może
zostawić tam nowego obrazu.

Tag `main` nie cofa się i nie przeskakuje na starszy commit: po skanie krok `main-revision` czyta z obrazu pod `main`
etykietę `org.opencontainers.image.revision`, a krok `main-order` (obraz z gitem, na pełnym klonie, bez poświadczeń)
pozwala przestawić `main` tylko wtedy, gdy ten commit jest przodkiem commitu potoku (albo nim samym) albo `main` jeszcze
nie istnieje. W przeciwnym razie `tag-main` wypisuje, że nowszy commit jest już wydany, i kończy się kodem 0 bez
kopiowania. Powód: ponowienie starego potoku albo wolniejszy potok starszego commitu zastąpiłby nowsze wydanie
(`git ls-remote` głowy `main` nie wchodzi w grę, bo krok nie ma dostępu do prywatnego repozytorium). Cofnięcie wydania to
commit odwracający zmianę, nie ponowienie starego potoku. Sekret `ghcr_token` jest w pięciu krokach: `image`, `digest`,
`image-scan-and-sbom`, `main-revision` i `tag-main`; kroki regctl logują się do pliku konfiguracji istniejącego tylko
na czas kroku (`umask 077`, `trap ... EXIT`). Nowy tag dochodzi bez wypychania warstw (kopia w obrębie jednego
repozytorium).

**Duży plik w obrazie, który się nie zmienia** (program Claude 320 MB w `cori-discord`, ONNX Runtime 30 MB
w `cori-kernel`): zwykły Kaniko zapisuje w warstwie bieżące daty, więc przy każdym wydaniu powstaje nowa warstwa
i serwer pobiera wszystko od nowa. Wtedy (wzór: oba te repozytoria; w szablonie tego nie ma, bo zmienia się tylko
program):

1. w `Dockerfile` skopiuj duży plik przed programem usługi,
2. w krokach Kaniko (`release.yaml` i `image-pr.yaml`) ustaw `extra_opts: --reproducible`; szczyt pamięci rośnie
   o około jedną trzecią,
3. po kroku `image` dodaj krok `image-date` (`regctl image mod --replace --config-time`): obraz bez dat ma rok 1,
   a serwery sprzątają nieużywane obrazy według daty; krok `digest` sprawdza, że data jest prawdziwa. `image-date`
   to szósty krok z sekretem `ghcr_token`.

**Nie rób tego w usłudze, która podaje pliki z obrazu i liczy `ETag` albo `Last-Modified` z daty pliku** (tak działa
`ServeFile`/`ServeDir` z `tower-http`, u nas `cori-tourism`): wszystkie pliki mają wtedy tę samą datę, więc przeglądarka
uzna starą stronę za aktualną. `cori-learning` liczy `ETag` z treści, więc może.

Pomiar w `cori-discord` (30.12.2026): pobranie samej zmiany 39 s, pobranie całości tego samego dnia 85 s przy spokojnym
dysku i 219 s przy zajętym.

Krok `main-order` jest czerwony (do przejrzenia przez człowieka), gdy etykieta obrazu pod `main` nie jest pełnym SHA
albo gdy git nie umie porównać commitów (kod 128): wolniejszy potok starszego commitu, którego klon nie zna nowszego
commitu, kończy się więc czerwono. To bezpieczne, bo `main` zostaje bez zmian. `main-revision` jest czerwony przy każdym
błędzie rejestru (sieć, logowanie, 5xx), nigdy nie jest odczytywany jako „brak `main`”. Krok `digest` sprawdza, że obraz
ma etykietę `revision` równą commitowi potoku. Tuż przed kopiowaniem `tag-main` czyta `main` jeszcze raz: jeśli
etykieta zmieniła się od kroku `main-order`, nie przestawia tagu i kończy się czerwono (kod 1, „main changed during this
release; re-run this pipeline”). Ryzyko rezydualne: kilka milisekund między tym
odczytem a kopią, bo rejestr nie ma operacji „przestaw, jeśli wciąż wskazuje X”.

Czerwony `tag-main` przy zielonym skanie = ponów potok (jeśli wygrał nowszy commit, ponowienie i tak skończy się zielono
bez zmiany, bo `main-order` uzna, że `main` nie jest przodkiem: `git merge-base` da kod 1); deployer nie zobaczy nowego obrazu, dopóki `main` się nie
przesunie. Ponowienie starego potoku na `main` nie cofa już `main` (krok `main-order` to blokuje).

## Z czym porównuje krok `masz`

Reguły `masz check` o zmianach (np. pliki bramek razem z kodem) widzą tylko różnicę od podanej bazy:

- **PR:** `git merge-base` gałęzi docelowej i `HEAD`.
- **`push` na `main` i uruchomienie ręczne:** pierwszy rodzic commita (`HEAD^1`), czyli `main` sprzed scalenia.
  `CI_PREV_COMMIT_SHA` nie jest bazą: to commit poprzedniego potoku gałęzi, bywa głową scalonego PR o tym samym drzewie
  co scalenie, i wtedy różnica jest pusta (`cori-redakcja`, potok 15). Zmienna służy tylko do poszerzenia różnicy, gdy
  leży dalej na linii pierwszych rodziców (kilka commitów wypchniętych bez commita scalającego).
- **Pierwszy commit repozytorium:** drzewo samo ze sobą.
- **Rodzica nie ma w klonie** (płytki klon) albo PR bez wspólnej bazy: krok jest czerwony.

Ograniczenia (scalaj zwykłym commitem scalającym, wtedy żadne nie występuje):

- Kilka commitów na `main` bez commita scalającego, także po „rebase and merge”: gdy poprzedni potok nie leży na linii
  `main` albo potok uruchomiono ponownie ręcznie, widać tylko ostatni commit. W pierwszym przypadku krok wypisuje ostrzeżenie.
- Gałąź, do której scalono `main`, wypchnięta na `main` bez nowego commita scalającego: pierwszym rodzicem jest wtedy
  commit gałęzi, a nie poprzedni `main`.

Klon zostaje pełny (`depth: 0`, `partial: false`). Test: `templates/test-masz-base.sh`.

## Wersje zasad i wydania

Repo usługi zapisuje w `.masz/wersje.toml` wersje (tagi wydań) `standards` i maszynowni, wobec których je ostatnio
sprawdzono (maszynownia, ADR 0016). Krok `masz` pobiera maszynownię z tego tagu, więc nowe zasady nie oblewają PR-ów
w repo, które jeszcze na nie nie przeszło.

- **„Dirty”:** krok `wersje` (`masz wersje`) jest czerwony, gdy istnieje nowsze wydanie któregoś repo zasad; potok
  zostaje zielony (`failure: ignore`). Ten sam krok uruchamia `masz check` z najnowszego tagu i wypisuje pliki
  szablonu i dokumentów `standards` zmienione od przypiętej wersji, czyli to, co trzeba przenieść.
- **Podbicie wersji:** osobny PR, który zmienia `.masz/wersje.toml` i przenosi zmiany szablonu. Plik przypięć jest
  bramką (U9), więc w tym PR-ze nie ma kodu usługi. Krok `masz` sprawdza już całe drzewo nowymi zasadami i blokuje.
  Zmian szablonu nic nie porównuje automatycznie (brak własnego checkera, O-04): pilnuje ich lista z kroku `wersje`
  i recenzja.
- **Wydanie `standards` albo maszynowni:** po scaleniu zmiany zasad tag `vX.Y.Z` na commicie scalenia z opisem zmian
  (`gh release create vX.Y.Z --notes ...`). PATCH: poprawka bez nowego wymagania. MINOR: nowe wymaganie albo reguła,
  która może oblać istniejące repo. MAJOR: zmiana, która wymaga przeróbek w repo (układ, format). Commit bez tagu
  nie trafia do żadnego repo. W `standards` PR wydania podbija też `tag` w `templates/rust-service/.masz/wersje.toml`
  na numer, który dostanie, żeby nowe repo startowały „czyste”.

## Pamięć podręczna kompilacji

`nas-vm` ma 3 vCPU (limit 2 CPU i 3 GiB na krok), a potoki z etykietą `pool: cori` idą zwykle na `pioxokomp`, więc zysk
daje tylko mniej kompilacji. Bot ma pamięć podręczną w nazwanych wolumenach Dockera dla kontroli; potok `main` spadł
z 28 do 9,4 min (18.12.2026, jeszcze z pamięcią także w budowie wydania; nowy czas do zmierzenia po rozdzieleniu). Szablon jej nie włącza,
bo wolumeny wymagają ustawienia repo „trusted volumes” w Woodpeckerze, a to zmiana uprawnień: decyzja Piotrka dla
każdego repo (ryzyko: potok może zamontować dowolną ścieżkę `nas-vm`, także gniazdo Dockera). Po zgodzie:
`PATCH /api/repos/<id>` z `{"trusted": {"volumes": true}}` i w kroku `check` (tylko tam) wolumeny
`cori-ci-<repo>-registry:/usr/local/cargo/registry` i `cori-ci-<repo>-target:/cache/target` oraz
`CARGO_TARGET_DIR: /cache/target` (wzór: `PioxolotlCori/discord`). Potoki PR-ów (także gałęzie tego samego repo, np.
Renovate: Woodpecker wymaga zatwierdzenia tylko dla forków) zapisują do tych wolumenów, więc repo z wolumenami **musi
rozdzielić potok na trzy workflow** w `.woodpecker/`: `ci.yaml` (kontrole, wolno mu mieć wolumeny, także `uv`),
`release.yaml` (tylko `push` i `manual` na `main`, rusza od razu obok kontroli, kroki `build` i `image`, bez żadnych
wolumenów, `CARGO_TARGET_DIR: /tmp/target`, kopiowanie `/tmp/target/release/...`; daje tylko etykietę `sha-<commit>`) i
`publish.yaml` (`depends_on: [ci, release]`, kroki `digest`, `image-scan-and-sbom`, `main-revision`, `main-order`,
`tag-main`, bez wolumenów; tylko on przesuwa etykietę `main`, za którą idzie automat wdrożeń). Każdy workflow ma własny,
czysty klon i katalog roboczy, więc to, co PR zapisał w pamięci podręcznej, nie dotrze do obrazu wydania. Samo
usunięcie wolumenów z kroku `build` nie wystarcza, bo `check`, `masz` i `wersje` dzielą z nim katalog roboczy (odstępstwo
O-18). Zaufane wolumeny to osobne ryzyko: potok PR-a może zamontować dowolną ścieżkę agenta (`nas-vm`, `pioxokomp`).
Każdy krok, który montuje wspólny wolumen (dziś `check`, w `standards` `template`), musi wziąć blokadę i odświeżyć
źródła (wzór: `.woodpecker/ci.yaml` w `discord` i `kernel`): po wszystkim, co wolumenu nie potrzebuje (apt, `rustup`,
pobranie narzędzi), `exec 9>>/cache/target/.ci-lock`, `flock -w 1800 9` (limit potoku to 60 min, a czekający krok
trzyma slot agenta), potem `find . -path ./.git -prune -o -path ./target -prune -o -type f -exec touch {} +` i
`cargo clean --locked -p <każdy członek workspace'u>` (lista z `cargo tree --workspace --depth 0 --prefix none
--format '{p}'`, z `test -n` na pustą listę, bo `cargo clean` bez `-p` kasuje wszystko). Cargo ocenia świeżość crate'ów
workspace'u po czasach modyfikacji plików, więc binarka testów zbudowana przez inny potok (inna gałąź) później niż klon
tego potoku wyglądałaby na świeżą i zostałaby uruchomiona zamiast kodu tego potoku (jądro 20.12.2026: testy nowej
grupy się nie wykonały, a CI było zielone). Blokada szereguje potoki na wspólnym wolumenie, `touch` i `cargo clean -p`
wymuszają przebudowę crate'ów workspace'u (także pozostałości ich skryptów budujących w `OUT_DIR`; zależności z rejestru
zostają w pamięci podręcznej). Uwaga: przycinanie `rm -rf /cache/target/*` oszczędza plik blokady tylko dlatego, że `*`
pomija pliki z kropką; zamiana na `rm -rf /cache/target` albo `find -delete` zniszczyłaby blokadę w trakcie działania
innego potoku. Raport JUnit zostaje wtedy w
`target/nextest/ci/junit.xml` obszaru roboczego, bo magazyn nextest (`[store] dir` w `.config/nextest.toml`) jest
liczony od katalogu repo, nie od `CARGO_TARGET_DIR` (sprawdzone na nextest 0.9.154), więc krok `masz` go widzi bez
zmian. Krok `template` tego repo buduje z `CARGO_TARGET_DIR=/cache/target` (wolumeny `cori-ci-standards-*`, zgoda
Piotrka 20.12.2026) i sprawdza `test -s target/nextest/ci/junit.xml`, więc podbicie nextest, które zmieni to zachowanie,
obleje CI tutaj, a nie w potoku usługi.

Kroki z `uv`/`uvx` usługi (np. `masz`, `wersje`) na tych samych zasadach dostają wolumen `cori-ci-<repo>-uv:/cache/uv` i
zmienne `UV_CACHE_DIR=/cache/uv/cache`, `UV_PYTHON_INSTALL_DIR=/cache/uv/python`, `UV_LINK_MODE=copy` (wzór:
`PioxolotlCori/maszynownia`). Bez tego każdy potok pobiera od nowa paczki, repo z gita i Pythona; poza domem, przez
tunel, potok maszynowni trwał przez to ok. dwóch minut zamiast ok. pół minuty. `uv` sam blokuje pamięć podręczną,
więc równoległe kroki mogą jej używać naraz. Ryzyko, które zostaje: potoki PR-ów i `main` piszą do tych samych
wolumenów, więc krok z PR-a może zostawić w nich coś, co potem przeczyta `main` (`uv sync --frozen` sprawdza skróty
z `uv.lock`, ale `uvx --from git+…` i katalog `target` już nie). Akceptowalne, póki PR-y robią tylko konta
`PioxolotlCori` i `Pioxolotl`, a PR-y z forków czekają na zatwierdzenie w Woodpeckerze; po zmianie któregoś z tych
warunków wolumeny trzeba rozdzielić na PR i `main`.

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
kontrolną (`cargo-deny`, `cargo-nextest`, `cargo-auditable`) podnosi się ręcznie razem z sumą z wydania na GitHubie.
