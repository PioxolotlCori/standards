# Zasady dla agentów

Standard nowej Cori: `PioxolotlCori/standards` (`docs/rust.md`, `docs/security.md`, rejestr odstępstw
`docs/deviations.md`). Tutaj tylko to, czego nie sprawdza CI.

- Każda zmiana zachowania zaczyna się od [docs/spec.md](docs/spec.md); test scenariusza ma znacznik `// spec: SVC-x.y`
  i komentarz `// Defect: ...` (co by przeszło bez tego testu).
- Najpierw gotowe: zanim napiszesz coś sam, szukasz utrzymywanej biblioteki z katalogu standardu.
- Kod, komentarze i logi po angielsku; teksty dla ludzi poza kodem; dokumentacja po polsku.
- `#[expect(lint, reason = "...")]` wolno, `#[allow]` i `unsafe` nie. Funkcja do 60 linii, plik do 400.
- Konfiguracja tylko przez `Config::from_source`; kod nie czyta środowiska bezpośrednio.
- Migracje tylko dopisują; nowa kolumna = wiersz w `docs/baza.md` (pilnuje test).
- Sekretów nie czytasz ani nie wypisujesz; wpisuje je człowiek.
- Odstępstwo od standardu = wpis w rejestrze odstępstw w `standards` z powodem, ryzykiem i wyzwalaczem powrotu.
- Przed wypchnięciem uruchom lokalnie kontrole z [README.md](README.md#rozwój).
