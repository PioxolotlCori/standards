# Rejestr odstępstw od modelu docelowego

[← Dokumentacja](README.md)

Model docelowy opisują 02, [08](rust.md) i [09](security.md).
Zasada z 04: od razu robimy tylko to, czego nie da się dorobić później bez utraty historii albo
przepisywania danych. Wszystko inne jest świadomym odstępstwem i ma wpis tutaj.

Każdy wpis mówi: co robimy zamiast modelu docelowego, dlaczego, jakie jest ryzyko i **co uruchamia powrót**
(wyzwalacz). Strażnik zgodności (na razie cron, potem usługa) co tydzień sprawdza, czy któryś wyzwalacz już zaszedł,
i pisze o tym w raporcie. Odstępstwo bez wyzwalacza jest niedozwolone. Rejestr zostaje jedną tabelą, bo strażnik czyta go
w całości; wpis, który potrzebuje dłuższego uzasadnienia, dostaje ADR w repozytorium, którego dotyczy. Nowe odstępstwo
i zamknięcie odstępstwa to PR w tym repo.

## Robimy od razu, bez odstępstw

| Element | Dlaczego bez odstępstwa |
|---|---|
| zapis każdej rozmowy, `trace_id`, łańcuch skrótów w dzienniku (od K0) | historii nie da się odtworzyć później |
| osobna baza i klucze świata Forsped (od pierwszych danych Forsped) | rozdzielanie danych później jest drogie |
| SBOM, skan obrazu, `gitleaks`, `cargo-deny` (od K0) | tanie, a dowody zbieramy od pierwszego wydania |
| kontrakt sieciowy tylko na granicach jądro ↔ usługi, węzły, Atlas | to jest model docelowy od 18.12.2026, nie odstępstwo |

## Odstępstwa

| ID | Zamiast modelu docelowego | Dlaczego | Ryzyko | Wyzwalacz powrotu | Od |
|---|---|---|---|---|---|
| O-01 | jądro jako jeden proces `kernel` z modułami brama, umysł, dziennik (osobne crate'y za traitami) zamiast trzech procesów | szybciej do działającej Cori; mniej wdrażania | umysł i sekrety bramy w jednej pamięci; restart jednego modułu restartuje wszystko | restart umysłu przeszkadza bramie, moduł potrzebuje innej maszyny albo pierwsza akcja w świecie poza odpowiedzią (K4) | K1 |
| O-02 | szyna za traitem z implementacją w pamięci i strumieniem z Postgresa zamiast NATS JetStream | jeden proces nie potrzebuje szyny sieciowej | brak trwałej kolejki między procesami (nie ma jeszcze drugiego procesu) | pierwsza usługa domenowa poza jądrem (K4) albo węzły (W2) | K1 |
| O-03 | obrazy bez podpisu `cosign` | budujemy i wdrażamy z własnego, zamkniętego CI | podmieniony obraz w rejestrze nie zostałby wykryty | pierwsze wydanie pobierane spoza domowego CI: instalacja brata, produkcja Forsped | K0 |
| O-04 | bez własnego checkera standardu; tylko gotowe narzędzia | K0 nie może utonąć w budowaniu narzędzi | R2, R5, R6 i licznik wyłączeń nie są sprawdzane automatycznie; pilnuje recenzent | drugie repo usługi z kodem Rust, najpóźniej jądro w K1 (repo próbne szablonu `template-trial` się nie liczy, bo nie jest usługą) | K0 |
| O-05 | bez testów mutacyjnych | nie ma jeszcze modułów krytycznych | testy mogą niczego nie sprawdzać | powstaje strażnik (K2): mutanty co noc dla modułów krytycznych | K0 |
| O-06 | strażnik zgodności jako cron Woodpeckera (nocny skan i porównanie z KEV), bez usługi, terminów i teczki | dowody i tak się zbierają; złożenie teczki to godzina | brak automatycznego licznika terminów napraw | z czegoś korzysta ktoś spoza rodziny (SaaS Forsped, instalacja brata) albo K3 | K0 |
| O-07 | bez rekordów decyzji | bot w K0 nic nie decyduje | brak | pierwsza decyzja strażnika albo modelu (K2) | K0 |
| O-09 | bez rejestru dostępu do danych osobowych | nie ma jeszcze encji osób spoza rodziny | brak | pierwsze encje osób spoza rodziny (K3) | K0 |
| O-10 | **rozmowa w jądrze, także rozmowy dzieci, idzie przez subskrypcję Claude** (Claude Code CLI w trybie bez okna, jak dziś w Hermesie i herdr), a nie przez klucz API | decyzja Piotrka z 18.12.2026: działa już w Hermesie, bez dodatkowych kosztów; trenowanie na danych wyłączone w ustawieniach konta | **(1) warunki:** dokumentacja Agent SDK mówi, że bez zgody Anthropic zewnętrzni twórcy nie mogą oferować w swoich produktach logowania claude.ai ani limitów subskrypcji. Użycie na własny użytek rodziny nie jest oferowaniem produktu, ale jest na granicy. **(2) limity:** rozmowy rodziny zużywają te same okna 5-godzinne i tygodniowe co agenci, więc trafiają do prognozy limitów (05). **(3) opóźnienie:** start CLI wydłuża czas do pierwszych słów; kryterium 2 s z K2 może nie przejść | instalacja dla kogokolwiek poza rodziną Piotrka (brat, sprzedaż) wymaga klucza API albo zgody Anthropic, bez wyjątku; poza tym: rozmowy rodziny zjadają limit potrzebny agentom albo pomiar K2 nie mieści się w 2 s. Przełączenie to jeden wiersz tabeli routingu modeli (kryterium K2) | K0 |
| O-11 | kolejka zleceń to tabela „Zadania” w dokumentach projektu, prowadzona przez agentkę, zamiast kolejki w jądrze. GitHub Projects odrzucone (decyzja Piotrka 19.12.2026: bez zależności od usług zewnętrznych) | zero budowania; własna kolejka powstanie przy przepisaniu projektów ze starej Cori | kolejka poza dziennikiem, bez prognozy limitów; zlecenia tylko przez rozmowę z agentką | przepisanie usługi projektów ze starej Cori albo K2: kolejka zleceń w jądrze, w dzienniku | K0 |
| O-12 | wdrażanie przez InfraAutomation (pyinfra, deployer z bramką) zamiast węzła pobierającego wydanie | działa dziś, ma bramki i wycofywanie | zależność od starego repo w Pythonie; luki spisujemy w 11 | W2: nowe repo `infra` | K0 |
| O-13 | dziennik bota w bazie na wspólnym serwerze Postgres na NAS-ie (jak `core` i `home`), bez `pgvector` | baza dla bota to jeden PR w InfraAutomation | brak rozszerzenia `pgvector`, potrzebnego od K2/K3 | K2: dołożenie `pgvector` do serwera albo osobny serwer jądra | K0 |
| O-14 | bot nowej Cori ma rolę administratora na własnym serwerze Discorda (`1583499377832362140`) zamiast listy uprawnień | decyzja Piotrka: serwer służy tylko nowej Cori, bot zakłada kanały i role sam | wyciek tokenu = przejęcie serwera; dotyczy tylko tego serwera | przed dołączeniem dzieci albo gości, albo przed przeniesieniem rodziny na ten serwer: lista uprawnień z 11 | K0 |
| O-15 | zapytania SQL bota sprawdzane w czasie działania (`sqlx::query`) zamiast przy kompilacji (`sqlx::query!` z katalogiem `.sqlx`) | generowanie `.sqlx` wymaga bazy przy każdej zmianie zapytań; w K0 jedna tabela | literówka w SQL wychodzi dopiero w testach z Postgresem (są w CI), nie przy kompilacji | moduły jądra w K1: zapytania sprawdzane przy kompilacji od pierwszego dnia | K0 |
| O-16 | SBOM obrazu powstaje w CI (`trivy`), ale nie jest dołączany do obrazu ani przechowywany | Woodpecker nie przechowuje artefaktów; atestacja wymaga podpisu (O-03) | brak dowodu SBOM dla konkretnego wydania poza możliwością ponownego wygenerowania z obrazu | razem z O-03: `cosign attest` SBOM-u przy podpisie | K0 |
| O-18 | bez `cargo-chef`; binarkę kompiluje krok `build` w CI, obraz ją tylko kopiuje. Pamięć podręczna kompilacji (nazwane wolumeny Dockera) tylko w repo z „trusted volumes” (od 18.12.2026: `discord`; od 20.12.2026 także `kernel`, `standards` i `maszynownia`, to ostatnie tylko z pamięcią podręczną `uv`, bez wolumenów kompilacji Rusta). Warunek: obraz wydania powstaje w osobnym workflow (`.woodpecker/release.yaml`) z własnym, czystym klonem, bez żadnych wolumenów, uruchamianym dopiero po zielonym workflow kontroli (`depends_on`). Zrobione w `discord`; w `kernel` krok `build` jest bez wolumenów, ale w tym samym workflow co `check` (do rozdzielenia tak samo) | `cargo-chef` daje coś tylko z pamięcią podręczną warstw Kaniko, a ta wymaga rejestru na cache; wolumeny wymagają zmiany uprawnień repo; potoki PR-ów zapisują do wspólnych wolumenów, więc obraz wydania nie może ich czytać ani dzielić z nimi katalogu roboczego | repo bez wolumenów kompiluje zależności od zera; obraz wydania zawsze kompiluje się od zera (czas do zmierzenia po scaleniu zmiany w `discord`). Kroki kontroli z wolumenami (cargo i `uv`) mogą być zatrute przez gałąź z tego samego repo, także Renovate (Woodpecker wymaga zatwierdzenia tylko dla forków), ale nie dotykają obrazu wydania. Wspólny wolumen kompilacji wymaga w kroku `check` blokady (`flock`) i odświeżenia czasów plików źródłowych (`touch`), inaczej cargo może uruchomić binarkę testów zbudowaną przez inny potok (zaobserwowane w `kernel` 20.12.2026). Zaufane wolumeny pozwalają potokowi PR-a zamontować dowolną ścieżkę agenta, czyli `nas-vm` i `pioxokomp` (etykieta `pool: cori`), także gniazdo Dockera | W1: agenci budujący z trwałą pamięcią podręczną albo budowanie obrazu dłuższe niż 20 min; wcześniej, gdy Woodpecker zacznie wymagać zatwierdzania także potoków z gałęzi tego samego repo (`require_approval: all`) | K0 |

## Zamknięte odstępstwa

| # | Odstępstwo | Zamknięte | Jak |
|---|---|---|---|
| O-08 | bot K0 bez eksportu OTLP (tylko logi JSON i `trace_id` w dzienniku) | 19.12.2026 | eksporter OTLP w bocie (`discord` #5), włączony w stacku `cori-discord` (InfraAutomation #392); pierwszy ślad `cori-discord` w VictoriaTraces 19.12.2026 08:01. Metryki i koszty modeli nie były warunkiem zamknięcia: to kryterium K2 |
| O-19 | testy uruchamia `cargo test` zamiast `cargo-nextest` | 19.12.2026 (szablon) | szablon `templates/rust-service` uruchamia testy przez `cargo-nextest` (profil `ci`, raport JUnit dla `masz check` U4); bot `discord` przechodzi przy przejściu na szablon (krok 6 maszynowni, po scaleniu maszynowni) i do tego czasu działa jak dotąd |
| O-17 | sekrety CI ustawione ręcznie w panelu Woodpeckera (`ghcr_token`) | 19.12.2026 | jeden sekret organizacji `PioxolotlCori` jako kod: wartość w sops w InfraAutomation (`hosts/nas-vm/secrets/woodpecker-secrets.sops.yaml`), jednostka `woodpecker-secrets` na `nas-vm` ustawia go przez API Woodpeckera po wdrożeniu i co 10 min, awaria idzie na #deploy (InfraAutomation #397, ADR 0004 stacka `woodpecker`); pierwsza synchronizacja 19.12 19:21, potok `template-trial` #30 wypchnął obraz. Zostaje: token API konta `PioxolotlCori` w sops i w `~/.config/cori/woodpecker-token` (jeden token na konto); po odbudowie Woodpeckera z pustą bazą token jest martwy, trzeba nowy w sops |
