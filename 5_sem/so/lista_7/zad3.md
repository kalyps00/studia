## 1. Księgowanie metadanych vs księgowanie danych

- Księgowanie metadanych (tryby `ordered` - domyślny w ext4, oraz `writeback`): do dziennika trafiają tylko zmiany metadanych (i-węzły, bitmapy, katalogi). Gwarantuje to spójność struktury systemu plików bez konieczności długiego `fsck`.
  - `writeback`: dane mogą trafić na dysk później niż metadane (szybko, ale po awarii w pliku mogą być stare „śmieci”).
  - `ordered`: jądro najpierw wymusza zapis danych na ich docelowe bloki, a dopiero potem zatwierdza metadane w dzienniku (brak śmieci w plikach, bez podwójnego zapisu danych).
- Księgowanie danych (tryb `journal`): do dziennika trafiają zarówno metadane, jak i bloki danych. Daje pełną spójność danych i metadanych, ale jest najwolniejsze, bo każdy zapis danych idzie na dysk dwukrotnie (raz do dziennika, raz w docelowe miejsce).

## 2. Format dziennika (JBD2 w ext4) i `logdump`

```bash
sudo debugfs -R "logdump" /dev/sda4 | head -n 60
```

Dziennik to specjalny, ukryty plik (w ext4 domyślnie i-węzeł nr 8), który działa jak bufor cykliczny o stałym rozmiarze (nowe transakcje nadpisują stare, już zapisane w docelowych miejscach na dysku).
Składa się z:

- Superbloku dziennika (blok 0 dziennika) - przechowuje rozmiar bloku, całkowitą liczbę bloków dziennika, numer początkowej sekwencji (_sequence number_) i indeks bloku, od którego należy zacząć odzyskiwanie.
- Ciągu transakcji - każda ma kolejny numer sekwencji i składa się z zestawu bloków sterujących oraz bloków z zawartością.

## 3. Bloki w pojedynczej transakcji

Każdy blok sterujący zaczyna się od 12-bajtowego nagłówka (`journal_header_s`: magic `0xc03b3998`, typ bloku, numer sekwencji).

- Descriptor block (blok deskryptora): zaczyna transakcję. Zawiera tablicę tagów, która mapuje kolejne bloki zapisane w dzienniku na ich docelowe numery bloków fizycznych na partycji.
- Bloki danych/metadanych: pełne obrazy zmodyfikowanych bloków (np. blok z tablicą i-węzłów, bitmapa), ułożone dokładnie w kolejności tagów z deskryptora.
- Revoke block (blok unieważnienia - opcjonalny): lista numerów bloków, których nie wolno odtwarzać ze starszych transakcji podczas recovery (chroni przed nadpisaniem świeżych danych starymi metadanymi).
- Commit block (blok zatwierdzenia): zamyka transakcję. Dopiero jego obecność (i poprawna suma kontrolna) oznacza, że transakcja jest kompletna i można ją odtworzyć po awarii. Jeśli go brakuje - całą transakcję się ignoruje.

## 4. Dlaczego operacje w dzienniku muszą być idempotentne?

Operacja jest idempotentna, jeśli wykonanie jej wielokrotnie daje ten sam efekt co wykonanie jej raz ($f(f(x)) = f(x)$).
Podczas odtwarzania dziennika po awarii (_replay_) system nie wie, które bloki zdążyły się już wcześniej zapisać w docelowym miejscu, a ponadto prąd może zgasnąć drugi raz w trakcie samego odtwarzania. Dlatego JBD2 stosuje księgowanie fizyczne - zapisuje w dzienniku całe, gotowe obrazy bloków (np. _„wpisz ten konkretny blok pod adres 500”_), a nie operacje przyrostowe (np. _„zwiększ licznik o 1”_). Nadpisanie bloku docelowego tym samym obrazem 1, 2 czy 5 razy zawsze da identyczny, spójny stan.
