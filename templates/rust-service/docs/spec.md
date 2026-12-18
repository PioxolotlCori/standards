# Specyfikacja: cori-service-template

Stan: RRRR-MM-DD, wersja 1. Testy wskazują scenariusz znacznikiem `// spec: SVC-x.y`; test `tests/docs.rs` oblewa
scenariusz bez znacznika, chyba że ma dopisek „akceptacja ręczna” z powodem.

## Cel

Jedno, dwa zdania: komu usługa służy i po co. Bez opisu implementacji.

## Poza zakresem

Co świadomie nie wchodzi do tej wersji.

## SVC-1. Życie procesu

Wspólne dla każdej usługi z szablonu: kontener sprawdza żywotność podkomendą `health`, nadzorca restartuje proces.

- **SVC-1.1** Działająca usługa zapisuje plik bicia serca co `CORI_HEARTBEAT_SECS` sekund; `health` kończy się kodem 0,
  gdy plik jest młodszy niż pięć odstępów, a kodem 1, gdy go nie ma albo jest starszy.
- **SVC-1.2** Błędna wartość zmiennej konfiguracji zatrzymuje start, a komunikat błędu podaje nazwę zmiennej.
- **SVC-1.3** SIGTERM kończy usługę czysto, z kodem 0, w czasie krótszym niż limit zatrzymania kontenera. (akceptacja ręczna: `podman stop` na obrazie; test automatyczny wymaga wysłania sygnału bez `unsafe`)
