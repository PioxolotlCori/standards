# Architektura: cori-service-template

[← Dokumentacja](README.md)

## Składniki

| Składnik | Gdzie | Rola |
|---|---|---|
| `main.rs` | binarka | logi JSON, hak paniki, sygnały, podkomendy `run` i `health` |
| `logging` | biblioteka | co hak paniki zapisuje w logu: tylko miejsce (plik, wiersz, kolumna) |
| `config` | biblioteka | konfiguracja ze źródła nazwanych wartości (środowisko albo mapa w testach) |
| `health` | biblioteka | plik bicia serca i jego sprawdzenie |

## Przepływ

Opis przepływu danych przez usługę: wejścia, zapis, wyjścia. Diagram w Mermaid, jeśli pomaga.

## Granice

Z kim usługa rozmawia (kontrakty, protokoły) i czego nie robi. Połączenia sieciowe opisuje
[service.app.yaml](../service.app.yaml).
