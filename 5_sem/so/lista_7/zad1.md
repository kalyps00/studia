## Fragmentacja systemu plików

Zjawisko, w którym bloki należące do jednego pliku nie leżą na dysku w jednym ciągłym ciągu, tylko są porozrzucane po różnych miejscach nośnika.
Szkodzi to wydajności: na HDD głowica musi ciągle przeskakiwać między ścieżkami (rośnie czas dostępu zamiast szybkiego odczytu sekwencyjnego), a dodatkowo rozrzucone pliki potrzebują więcej metadanych do opisania ich położenia, co spowalnia cały system plików.

## Odroczony przydział bloków (_delayed allocation_)

Podczas wywołania `write()` system plików nie przydziela od razu fizycznych bloków na dysku, tylko trzyma dane w _page cache_ w RAM-ie i odkłada alokację do momentu faktycznego zrzutu na dysk (_writeback_). Dzięki temu przy zrzucie alokator może scalić wiele małych zapisów i przydzielić im jeden ciągły zakres (w ext3 bloki były alokowane od razu przy `write()`, więc się przeplatały). Dodatkowo pliki tymczasowe często znikają jeszcze z RAM-u, zanim trafią na dysk, więc nie zostawiają „dziur” w wolnym miejscu.

## Zakresy (_extents_)

Zastępują tradycyjne listy wskaźników i bloki pośrednie z ext3. Jeden 12-bajtowy deskryptor opisuje cały ciągły przedział bloków (adres startowy i długość), zamiast trzymać osobny wskaźnik na każdy blok. Taki pojedynczy zakres obejmuje do $2^{15}$ bloków, czyli 128 MB przy bloku 4 KB. W samym i-węźle mieszczą się 4 zakresy (ciągły plik do 512 MB nie potrzebuje żadnych dodatkowych bloków metadanych), a dopiero powyżej tej liczby tworzy się płytkie drzewo zakresów.

## Czy liczba wolnych bloków może wzrosnąć po defragmentacji?

Tak. Same dane zajmują tyle samo miejsca, ale mocno pofragmentowany plik wymagał wielu zakresów, które nie mieściły się w i-węźle i zajmowały dodatkowe bloki metadanych (drzewo zakresów). Po defragmentacji plik układa się w ciągłe obszary, potrzebuje mniej zakresów, więc zbędne bloki metadanych są zwalniane i wracają do puli wolnych bloków.

## Prosty algorytm defragmentacji

1. Utwórz tymczasowy i-węzeł.
2. Przydziel mu ciągłe bloki o rozmiarze pliku za pomocą alokatora wieloblokowego (`mballoc`).
3. Skopiuj zawartość oryginalnego pliku przez _page cache_ i zapisz ją w blokach tymczasowego i-węzła.
4. Atomowo podmień wskaźniki (zakresy) z tymczasowego do oryginalnego i-węzła, zwolnij stare bloki i usuń tymczasowy i-węzeł.

## Streszczenie artykułu

- **Powód powstania:** limit 16 TB w ext3 (32-bitowe adresowanie bloków) i chęć poprawy wydajności przy zachowaniu stabilności oraz łatwej migracji.
- **Skalowalność:** 48-bitowe adresowanie (FS do 1 EB, plik z 2 TB do 16 TB), dziennik JBD2, zniesienie limitu 32 tys. podkatalogów (z drzewami HTree), większe i-węzły (256 B) na nanosekundowe znaczniki czasu i szybkie atrybuty rozszerzone (_fast EAs_).
- **Wydajność:** zakresy, odroczony przydział, prealokacja (`fallocate`), szybszy `e2fsck` (2-20x dzięki pomijaniu nieużywanych i-węzłów) oraz sumy kontrolne CRC32 w dzienniku, które eliminują _two-phase commit_ (zysk do 20%).
- **Migracja i testy:** ext3 można zamontować jako ext4 bez formatowania (stare pliki działają po staremu, nowe w zakresach). Benchmarki (FFSB, Postmark, IOzone) pokazały ok. 30-35% wzrostu przepustowości względem ext3.
