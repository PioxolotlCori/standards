# Licznik użycia funkcji

[← Dokumentacja](README.md)

Stan na: 2026-12-30. Każda usługa Cori liczy, ile razy i kiedy ostatnio użyto każdej jej funkcji. Przy przeglądzie
wiadomo wtedy bez zgadywania, czego nikt nie używał od 90 dni i co można usunąć.

## Co liczyć, czego nie

Funkcja to coś, co człowiek albo agentka robi z usługą i co da się z niej usunąć osobno: akcja z tagu, cofnięcie,
strona, trasa API, komenda, polecenie bota.

| Liczone | Nie liczone |
|---|---|
| działanie człowieka albo agentki, które usługa przyjęła i zaczęła wykonywać | sygnał życia (`health`, `/healthz`), bicie serca |
| otwarcie strony przez zalogowaną osobę, odczyt przez API | zdarzenie zwrotne automatu (np. wynik akcji z Home Assistanta) |
| ta sama funkcja z dwóch wejść to dwie nazwy (strona i API) | prośba odrzucona: brak uprawnień, zły token, powtórka |
| | zadania z zegara i sprzątanie wewnątrz usługi |
| | samo polecenie `usage` |
| | logowanie i wylogowanie |
| | komendy administracyjne (np. dodanie osoby, wymiana tokenu, lista osób) |

Licznik trzyma nazwę funkcji, liczbę, czas ostatniego użycia i początek liczenia. **Nigdy kto użył i nigdy treść.**

## Nazwy

- `obszar.czynność`, po angielsku, małe litery: `scan.evening`, `undo.page`, `journal.api`.
- Lista jest zamknięta i leży w kodzie (makro `features!`), więc nigdy nieużyta funkcja też jest w raporcie, z zerem.
  Nowa funkcja dostaje nazwę w tym samym PR-ze co kod; recenzja sprawdza, że żadnej nie brakuje.
- Nazwy się nie zmienia: nowa nazwa liczy od zera. Gdy trzeba, przenieś liczby migracją albo ręcznie w pliku.

## Gdzie leżą liczby

| Usługa | Magazyn |
|---|---|
| ma bazę Postgres | tabela `feature_usage` w jej bazie |
| nie ma bazy | plik przez `usage::file::UsageFile`, na wolumenie (nie w `/tmp`) |

Nie metryki i nie logi: licznik w pamięci zeruje się po restarcie, a usługi Cori nie wystawiają metryk, które coś by
zbierało. Logi są trzymane 90 dni z limitem miejsca, więc najstarsze mogą zniknąć wcześniej, a funkcji nigdy nieużytej
w nich nie ma. Zapis robi sama usługa w chwili użycia; nic jej nie odpytuje.

Błąd zapisu nie psuje funkcji: trafia do logu (`usage.record_failed`) i tyle. W usłudze z bazą zapis idzie w tle, żeby
wolna baza nie opóźniała odpowiedzi.

W usłudze z bazą zapis licznika **ma limit czasu (najwyżej 5 s, razem z czekaniem na połączenie) i najwyżej jeden
zapis idzie naraz**, żeby zawieszona tabela licznika nie zajęła puli połączeń. Limit ustaw także po stronie serwera
(`SET LOCAL statement_timeout`), krótszy niż po stronie usługi: samo porzucenie zapytania przez klienta zostawia
połączenie czekające na blokadę. Użycie, którego nie dało się zapisać, przepada i trafia do logu
(`usage.record_failed`).

## Jak dołożyć do usługi

1. Skopiuj albo zostaw `src/usage.rs` z szablonu i dopisz listę funkcji:

   ```rust
   crate::features! {
       /// The functions of the service.
       pub enum Function {
           ScanEvening => "scan.evening",
           JournalPage => "journal.page",
       }
   }
   ```

2. Przy starcie zarejestruj całą listę (`register`), żeby wiadomo było, od kiedy się liczy.
3. W miejscu, gdzie funkcja jest przyjęta, zawołaj `record`.
4. Dodaj podkomendę `usage` (argumenty: `usage::parse_args`, wydruk: `usage::render`).
5. Testy: użycie zmienia licznik i datę; nieużyta funkcja jest w raporcie z zerem; niezapisany licznik nie psuje
   funkcji. Wzór specyfikacji: `openspec/specs/licznik-uzycia` w szablonie.

Usługa bez bazy:

```rust
let usage = UsageFile::new(path); // CORI_USAGE_FILE on a mounted volume
usage.register::<Function>(SystemTime::now());
usage.record(Function::ScanEvening, SystemTime::now());
let rows = usage.report::<Function>(SystemTime::now())?;
```

Usługa z bazą (wzór: `cori-house`, `src/usage.rs` i `src/usage/db.rs`):

```sql
CREATE TABLE feature_usage (
    feature TEXT PRIMARY KEY,
    uses BIGINT NOT NULL DEFAULT 0,
    last_used_at TIMESTAMPTZ,
    tracked_since TIMESTAMPTZ NOT NULL
);

-- one use; $1 = name, $2 = time
INSERT INTO feature_usage (feature, uses, last_used_at, tracked_since) VALUES ($1, 1, $2, $2)
ON CONFLICT (feature) DO UPDATE
SET uses = feature_usage.uses + 1, last_used_at = greatest(feature_usage.last_used_at, $2);
```

## Jak przeczytać listę nieużywanych od 90 dni

W kontenerze usługi (nazwę kontenera pokaże `docker ps`):

```sh
docker exec <kontener> /usr/local/bin/<usługa> usage --unused 90
```

Bez `--unused` wypisuje wszystkie funkcje. Przykład:

```text
undo.api    uses=0    last_used=never      tracked=120d
undo.page   uses=14   last_used=93d_ago    tracked=200d
```

Nieużywana od 90 dni to taka, której ostatnie użycie było co najmniej 90 dni temu, a gdy nie było żadnego, liczymy ją
od co najmniej 90 dni. Funkcja liczona krócej nie trafia na tę listę, bo nic jeszcze o niej nie wiadomo: pusta lista
w pierwszych 90 dniach po wdrożeniu nie znaczy, że wszystko jest używane.

W usłudze z bazą to samo zapytaniem (nie pokaże funkcji, której usługa nie zdążyła zarejestrować, i pokaże nazwy
usunięte z kodu):

```sql
SELECT feature, uses, last_used_at, tracked_since
FROM feature_usage
WHERE coalesce(last_used_at, tracked_since) <= now() - interval '90 days'
ORDER BY feature;
```
