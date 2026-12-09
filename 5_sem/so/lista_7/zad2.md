```bash
sudo debugfs /dev/sda4
```

1. **Fragmentacja i grupy bloków:**
   - `freefrag` - histogram wolnych zakresów (dużo małych = duża fragmentacja).
     ```bash
     sudo sync && sudo debugfs -R "freefrag" /dev/sda4
     ```
   - `stats` - superblok, flagi systemu plików i opis grup bloków.

2. **Zakresy dużego pliku:**
   - `extents /swap.img` - poziom drzewa (`0/1` korzeń w i-węźle, `1/1` liście), bloki logiczne, bloki fizyczne, długość.

3. **Symlink w i-węźle:**
   - `stat /bin` - mały rozmiar (7 B), 0 zaalokowanych bloków - sprawdzamy numer i-węzła.
   - `idump <nr_inoda>` - w surowym zrzucie i-węzła widać wprost ścieżkę (`usr/bin`).

4. **Do jakiego pliku należy blok:**
   - `blocks /etc/passwd` -> numer bloku.
   - `icheck <blok>` -> numer i-węzła.
   - `ncheck <inode>` -> ścieżka do pliku.

5. **Reprezentacja liniowa małego katalogu:**
   - `mkdir /var/tmp/tmpdir && touch /var/tmp/tmpdir/p1 /var/tmp/tmpdir/p2`
   - `blocks /var/tmp/tmpdir` ->`bdump <blok>`
   - Format wpisu: 4 B numer i-węzła (little-endian), 2 B `rec_len` (długość wpisu), 1 B`name_len` (długość nazwy), 1 B typ pliku, potem nazwa.
