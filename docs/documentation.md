# Dokumentacja usług: złoty standard

[← Dokumentacja](README.md)

Stan na: 2026-12-30. Dotyczy repozytoriów z szablonu `templates/rust-service`; starsze repo dochodzą do niego przy
kolejnych zmianach.

## Dla kogo i po co

- **Człowiek spoza kodu** (właściciel, ktoś z rodziny, brat przy własnej instalacji): po co usługa jest, z czym rozmawia,
  co się dzieje, gdy coś się zdarzy, i jak ją postawić.
- **Agent albo programista przy zmianie:** co usługa ma robić, dlaczego jest zbudowana tak, a nie inaczej, jakie ma dane
  i kontrakty.

Dokumentacja leży w repo usługi, w Markdownie, i zmienia się tym samym PR-em co kod. Tak opisuje „docs as code”
książka o inżynierii w Google ([rozdział 10](https://abseil.io/resources/swe-book/html/ch10.html)): pod kontrolą wersji,
z właścicielem, przeglądana i zmieniana razem z kodem. To opis praktyki jednej dużej firmy, nie pomiar skuteczności.

## Co, gdzie i co pilnuje zgodności

„Utrzymuje” zawsze autor zmiany (zwykle agent), a recenzja sprawdza. Kolumna „pilnuje” mówi, co **dziś** zatrzyma
scalenie. „Nic” znaczy, że plik może się rozjechać z kodem i nikt tego automatycznie nie zauważy. `markdownlint-cli2`
w CI sprawdza tylko formę Markdown, nie treść, odnośniki ani składnię diagramów.

| Co | Gdzie | Pilnuje zgodności |
|---|---|---|
| po co jest usługa, polecenia, rozwój | `README.md` | nic |
| składniki, przepływ, granice | `docs/arch.md` | `masz check` L7, gdy włączona: są oba diagramy i każde połączenie z `service.app.yaml`; rysowania i prawdziwości nic ([Egzekwowanie](#egzekwowanie)) |
| mapa danych (każda kolumna) | `docs/baza.md`, gdy jest baza | test `tests/docs.rs`: kolumny z `CREATE TABLE` mają wiersz (`ALTER TABLE` nie widzi; opisów nie sprawdza) |
| instalacja i czynności krok po kroku | `docs/howto/` | nic |
| decyzje z odrzuconymi wariantami | `docs/adr/` (MADR) | `masz check` L6: nazwa, numer, status; treść nic |
| słownik pojęć | `docs/glossary.md`, gdy pojęć jest dużo | nic |
| część biznesowa (role, przepływy) | `docs/biznes/`, tam gdzie jest | nic |
| co dalej | `docs/roadmapa.md` | nic |
| co usługa ma robić: wymagania i scenariusze | `openspec/specs/` | `masz check` (układ, identyfikatory, test do każdego scenariusza i jego wynik) i test `tests/docs.rs` |
| API HTTP | OpenAPI wytwarzane z kodu | w szablonie nic (nie ma HTTP); usługa z API dodaje test porównujący plik z kodem (wzór: `kernel`) |
| połączenia usługi | `service.app.yaml` | zgodności z kodem nic (`masz check` L7 pilnuje tylko, że są na diagramie); schemat sprawdza ręcznie `check_services.py --app` z InfraAutomation; [Atlas](https://atlas-cori.maszlanka.pl:8443/mapa) pokazuje problemy po fakcie |
| historia zmian | `CHANGELOG.md` | nic (składa go `git-cliff` z commitów) |

Dlaczego tak:

- **Podział według potrzeby czytelnika.** [Diátaxis](https://diataxis.fr/) rozróżnia samouczek, instrukcję, opis
  referencyjny i wyjaśnienie. U nas instrukcje to `howto/`, referencja to `baza.md`, OpenAPI i specyfikacje, wyjaśnienia
  to `arch.md` i `adr/`. Samouczków nie wymagamy.
- **`arch.md` to skrót [arc42](https://docs.arc42.org/section-5/)**, nie cały szablon: budowa (sekcja 5 arc42, tam
  obowiązkowa) i [kilka typowych scenariuszy działania](https://docs.arc42.org/section-6/) (sekcja 6).
- **Decyzje w [MADR](https://adr.github.io/madr/):** lekki format Markdown na decyzję i jej uzasadnienie.
- **Wymagania w [OpenSpec](https://github.com/Fission-AI/OpenSpec):** zwykły Markdown z wymaganiami i scenariuszami,
  który da się powiązać z testami.
- **[OpenAPI](https://spec.openapis.org/oas/latest.html)** to standardowy opis API HTTP;
  [`utoipa`](https://docs.rs/utoipa/latest/utoipa/) wytwarza go z typów i tras w Rust, więc nie pisze się go ręcznie.
- **Pilnowanie maszyną.** W [studium trzech projektów przemysłowych](https://wwwbroy.in.tum.de/publ/papers/2009_icpc_feilkas.pdf)
  dokumentacja architektury i kod nie były zgodne, a 70-90% niezgodności wynikało z braków w dokumentacji, nie w kodzie.
  To mała próba i stare badanie; nie pokazuje, że nasze reguły to naprawią.

## Połączenia w `service.app.yaml`

- **`to` i `from` to usługa na drugim końcu, nie pośrednik.** Gdy ruch idzie przez Traefika (albo inny pośrednik),
  wpisz usługę docelową, a w `purpose` „przez Traefika”.
- **Jedno połączenie opisuje jedna strona: ta, która je otwiera.** Strona przyjmująca wpisuje je u siebie (`from`) tylko
  wtedy, gdy dzwoniący nie ma własnego `service.app.yaml` (np. Home Assistant, komputer w domu).

## Diagramy

Diagramy to [Mermaid](https://mermaid.js.org/intro/) w Markdownie: tekst w repo, widoczny w diffie, który
[GitHub rysuje sam](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/creating-diagrams).

W `docs/arch.md` są **obowiązkowe dwa**:

1. `## Składniki`: „co jest w środku”, `flowchart` z głównymi częściami programu i przepływem między nimi (poziom
   składników [C4](https://c4model.com/diagrams/component)). Bez klas i funkcji.
2. `## Przepływ`: jedno typowe zdarzenie od początku do końca, `flowchart` albo `sequenceDiagram`.

Zasady:

- **Każde połączenie z `service.app.yaml` jest na diagramie składników.** Węzeł drugiego końca ma w nazwie to, co stoi
  w `to` (albo `from`), np. `cori-postgres`; obok może stać nazwa zwykłymi słowami.
- **Połączenie przez pośrednika:** węzeł nazywa cel i pośrednika, np. „kalendarz z usługi home, przez traefik”.
- **Połączenia domyślnie wyłączone** też są na diagramie, a pod nim stoi zdanie, które z nich są wyłączone.
- **Czytelność na telefonie:** krótkie etykiety; `flowchart LR` tylko do około 4 warstw, przy dłuższym łańcuchu `TD`;
  bez strzałek wstecz.
- Najwyżej około 15 węzłów; większy obraz dzieli się na osobne diagramy.
- Nazwy zrozumiałe dla człowieka spoza kodu („sprawdzanie terminów”, nie `OverdueTask`); strzałki opisane, gdy nie
  wiadomo, co nimi płynie.
- Diagram pokazuje stan obecny. Plany idą do `roadmapa.md`.

```mermaid
flowchart LR
    User["przeglądarka"] -->|"otwiera stronę"| Web["strony usługi"]
    Loop["sprawdzanie terminów"] --> Db[("baza w cori-postgres")]
    Web --> Db
```

C4 **nie** każe rysować składników: za wystarczające dla większości zespołów uważa
[diagramy kontekstu i kontenerów](https://c4model.com/diagrams), a
[diagramy składników](https://c4model.com/diagrams/component) tylko, gdy coś dają, najlepiej generowane. Wymagamy ich
z własnego wyboru: nasza usługa to zwykle jeden proces z bazą, więc diagram kontenerów prawie nic nie mówi, a połączenia
między usługami rysuje już Atlas z `service.app.yaml`. Dowodu, że to się sprawdzi, nie mamy; utrzymanie ręczne to
ryzyko, które zmniejsza mała liczba węzłów.

### Dozwolony wycinek składni

Ten sam wycinek czyta `masz check` i ma go rysować własny czytnik w Atlasie, więc w `flowchart` używamy tylko:

- `flowchart LR` albo `flowchart TD`,
- węzły `id["tekst"]` i `id[("tekst")]` (baza albo plik),
- strzałki `-->`, `-->|"opis"|` i `<-->`,
- ramki `subgraph id["tytuł"]` … `end`.

W `## Przepływ` może też być `sequenceDiagram`.

### Narysuj przed commitem

GitHub pokazuje błąd składni dopiero po wypchnięciu. Lokalnie (Linux albo WSL, w katalogu repo) obrazki powstają
w katalogu tymczasowym; obejrzyj je:

```bash
d=$(mktemp -d) && cp docs/arch.md "$d/" &&
  podman run --rm -u root -v "$d:/data" docker.io/minlag/mermaid-cli -i /data/arch.md -o /data/out.md -e png &&
  ls "$d"
```

## Czego nie używamy i dlaczego

| Narzędzie | Czym jest | Dlaczego nie teraz |
|---|---|---|
| [LikeC4](https://likec4.dev/) | architektura jako kod, widoki z jednego modelu | drugi język i narzędzie do budowania; mapę całości daje już Atlas |
| [Structurizr](https://docs.structurizr.com/) | model C4 w DSL i diagramy z niego | jak wyżej |
| [DMN](https://www.omg.org/spec/DMN) | notacja i język wyrażeń do modelowania decyzji | reguły decyzji mamy w kodzie i scenariuszach OpenSpec; nie mamy silnika, który by DMN wykonywał |
| [AsyncAPI](https://www.asyncapi.com/docs/concepts/asyncapi-document) | opis API opartego na komunikatach | nie mamy kolejki zdarzeń z odbiorcami z innych repo |

**Wyzwalacz powrotu do AsyncAPI:** pierwsza kolejka zdarzeń z odbiorcą spoza jednego repo.

## Egzekwowanie

Pilnuje reguła L7 w `masz check`
([maszynownia od v0.5.0](https://github.com/PioxolotlCori/maszynownia/blob/v0.5.0/docs/adr/0002-reguly-masz-check.md)).
Działa tylko w repo z `[architecture] enabled = true` w `.masz/config.toml`; nowa usługa z szablonu ma ją włączoną.
Repo bez `.masz` nic nie pilnuje.

L7 **sprawdza**:

- jest `docs/arch.md`, w `## Składniki` co najmniej jeden `flowchart` (albo `graph`) z węzłem, a w `## Przepływ`
  `flowchart` z węzłem albo `sequenceDiagram` z treścią;
- każdy koniec połączenia z `connections` w `service.app.yaml` jest jako całe słowo w etykiecie węzła albo ramki
  diagramu składników (opisy strzałek się nie liczą);
- diagram, którego nie umie przeczytać (nieznany typ albo składnia, niezamknięta ramka), oblewa jako `UNMEASURED`;
  więcej niż 15 węzłów to tylko uwaga.

L7 **nie sprawdza**:

- czy diagram da się narysować: czyta wycinek składni własnym czytnikiem, nie przez Mermaid;
- czy diagram jest prawdziwy: brakującą część programu, złą strzałkę i usunięte już połączenie przepuści.

Repo, które włącza regułę z brakami, może je zapisać na listę w `.masz/baseline.json`, która może tylko maleć.

Recenzująca zmianę sprawdza więc dalej:

1. Oba diagramy się rysują (polecenie wyżej albo podgląd na GitHubie) i da się je zrozumieć bez czytania kodu.
2. Zmiana, która dodaje, usuwa albo przestawia część programu lub połączenie, zmienia też diagram, a diagram zgadza się
   z kodem.
3. Pozostałe pliki z tabeli z wpisem „nic”, których dotyczy zmiana, są poprawione w tym samym PR.
