# Specyfikacja: licznik użycia

## Purpose

Przy przeglądzie usługi wiadomo bez zgadywania, ile razy i kiedy ostatnio użyto każdej jej funkcji oraz czego nikt nie
używał od 90 dni. Liczy się działanie człowieka albo agentki, nie sygnał życia ani wewnętrzny automat. Zasady:
`docs/usage.md` w `PioxolotlCori/standards`.

## Requirements

### Requirement: Liczenie użyć

**ID**: USE-001

Usługa MUST liczyć każde użycie funkcji z zamkniętej listy w kodzie i zapamiętywać czas ostatniego. Liczby MUST
przeżywać restart. MUST NOT zapisywać, kto użył, ani czego dotyczyło użycie. Błąd zapisu licznika MUST NOT zmieniać
wyniku samej funkcji.

#### Scenario: USE-001.1 Użycie zmienia licznik i datę, nieużyta funkcja ma zero

- **GIVEN** lista dwóch funkcji, z których jedna została użyta dwa razy
- **WHEN** czytany jest raport
- **THEN** użyta ma licznik 2 i czas drugiego użycia
- **AND** druga jest na liście z licznikiem 0 i bez czasu użycia

#### Scenario: USE-001.2 Liczby przeżywają restart

- **GIVEN** funkcja użyta przed restartem
- **WHEN** usługa startuje od nowa
- **THEN** licznik, czas ostatniego użycia i początek liczenia są takie jak przed restartem

#### Scenario: USE-001.3 Niezapisany licznik nie psuje funkcji

- **GIVEN** magazynu licznika nie da się zapisać
- **WHEN** funkcja jest używana
- **THEN** wywołanie licznika kończy się bez błędu dla wywołującego, a porażka trafia do logu

#### Scenario: USE-001.4 Uszkodzony magazyn nie jest nadpisywany

- **GIVEN** plik licznika z błędną linią
- **WHEN** funkcja jest używana
- **THEN** plik zostaje bez zmian, a odczyt raportu kończy się błędem

### Requirement: Raport nieużywanych

**ID**: USE-002

Raport MUST pokazywać wszystkie funkcje z listy, a na żądanie tylko nieużywane od zadanej liczby dni, licząc od
ostatniego użycia, a dla nigdy nieużytych od początku liczenia.

#### Scenario: USE-002.1 Dziewięćdziesiąt dni

- **GIVEN** liczenie od dnia 0, jedna funkcja użyta dnia 10, druga nigdy
- **WHEN** raport nieużywanych od 90 dni jest czytany dnia 89, 90 i 100
- **THEN** dnia 89 jest pusty, dnia 90 ma tylko nigdy nieużytą, dnia 100 obie

#### Scenario: USE-002.2 Argumenty polecenia

- **GIVEN** polecenie `usage`
- **WHEN** dostaje nic, `--unused 90` albo co innego
- **THEN** pierwsze to wszystkie funkcje, drugie nieużywane od 90 dni, a reszta jest odrzucana
