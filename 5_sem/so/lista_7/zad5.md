# Systemy operacyjne - Lista 7, Zadanie 5

## 1. Trawersowanie ścieżki `/usr/bin/cc` (start od i-węzła `2`)
W `ext4` katalog główny `/` ma zawsze zarezerwowany numer i-węzła **`2`**. Jądro odczytuje i-węzeł `2`, szuka kolejnego wpisu w katalogu, przechodzi do jego i-węzła i powtarza to dla każdego segmentu ścieżki:

```bash
stat /
ls -lia / | grep -w usr        # numer i-węzła katalogu usr

stat /usr
ls -lia /usr | grep -w bin     # numer i-węzła katalogu bin

stat /usr/bin
ls -lia /usr/bin | grep -w cc  # wpis cc (zwykle symlink!)

stat /usr/bin/cc               # metadane samego symlinka
stat -L /usr/bin/cc            # metadane docelowej binarki (po rozwiązaniu linków)
namei -l /usr/bin/cc           # podgląd całej ścieżki z symlinkami
```

## 2. Jak sterownik znajduje $i$-ty bajt pliku na dysku?
Niech $B$ to rozmiar bloku (domyślnie $4096\text{ B}$):
1. **Numer bloku logicznego:** $\text{logical\_block} = \lfloor i / B \rfloor$ oraz **offset w bloku:** $\text{offset} = i \bmod B$.
2. Sterownik przeszukuje **drzewo zakresów (*extents*)** w i-węźle pliku, szukając zakresu spełniającego `ee_block` $\le \text{logical\_block} <$ `ee_block + ee_len`.
3. **Numer bloku fizycznego:**
   $$\text{physical\_block} = \text{ee\_start} + (\text{logical\_block} - \text{ee\_block})$$
4. **Fizyczny adres bajtu na partycji:** $\text{physical\_block} \cdot B + \text{offset}$.

*(W `ext2`/`ext3` zamiast zakresów sterownik przechodzi przez tablicę wskaźników bezpośrednich i bloków pośrednich).*

## 3. Czemu nie można tworzyć hard linków między różnymi systemami plików (`EXDEV`)?
```bash
ln /proc/version /tmp/test
# Błąd: Invalid cross-device link (EXDEV)
```
* Wpis w katalogu (hard link) przechowuje wyłącznie parę **(nazwa, numer i-węzła)** i zwiększa licznik dowiązań (`i_links_count`) - nie ma w nim identyfikatora partycji ani systemu plików.
* Numeracja i-węzłów jest **lokalna dla każdego systemu plików** (ten sam numer na dwóch partycjach oznacza inne pliki).
* Dodatkowo różne systemy plików można osobno odmontowywać, a `/proc` to wirtualny pseudo-system plików w pamięci RAM (bez trwałych i-węzłów na dysku). Dlatego `link(2)` blokuje takie operacje błędem **`EXDEV`**.