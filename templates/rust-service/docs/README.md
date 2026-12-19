# Dokumentacja cori-service-template

[← README](../README.md)

| Dokument | Po co |
|---|---|
| [../openspec/specs/](../openspec/specs/zycie-procesu/spec.md) | co usługa ma robić: wymagania `SVC-NNN` i scenariusze `SVC-NNN.n` (OpenSpec), do których odwołują się testy |
| [arch.md](arch.md) | jak to działa: składniki, przepływ, granice |
| [adr/](adr/README.md) | decyzje z odrzuconymi wariantami |
| [howto/instalacja.md](howto/instalacja.md) | instalacja od zera, także u kogoś innego |
| [roadmapa.md](roadmapa.md) | co dalej z usługą |
| [../CHANGELOG.md](../CHANGELOG.md) | historia zmian z commitów (Conventional Commits) |

Usługa z bazą danych dokłada `baza.md` (mapa danych); test `tests/docs.rs` pilnuje, żeby opisywała każdą kolumnę
z `migrations/`.
