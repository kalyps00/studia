## Zadanie 4

### 1. Polecenie i pola z `/proc/<pid>/status` (`proc_pid_status(5)`)

```bash
cat /proc/$PPID/status | egrep 'Vm|Rss'
```

- `VmPeak` - maksymalny dotychczasowy `VmSize`
- `VmSize` - bieżący rozmiar całej pamięci wirtualnej procesu
- `VmLck` - pamięć zablokowana w RAM (`mlock`, bez swapu)
- `VmPin` - pamięć przypięta w RAM (nie może być też przenoszona przez jądro, np. pod DMA)
- `VmHWM` - maksymalny dotychczasowy `VmRSS` (High Water Mark)
- `VmRSS` - pamięć rezydentna w RAM (`RssAnon + RssFile + RssShmem`)
- `RssAnon` - rezydentna pamięć anonimowa (sterta, stos, `MAP_ANONYMOUS`)
- `RssFile` - rezydentne odwzorowania plików (kod, biblioteki, pliki w `mmap`)
- `RssShmem` - rezydentna pamięć współdzielona (`shm`, `tmpfs`, anonimowe `MAP_SHARED`)
- `VmData` - rozmiar danych prywatnych (m.in. sterta i prywatne anonimowe mapowania)
- `VmStk` - rozmiar stosu
- `VmExe` - rozmiar kodu (`.text`) samego programu (bez bibliotek)
- `VmLib` - rozmiar kodu bibliotek współdzielonych
- `VmPTE` - rozmiar tablic stron procesu
- `VmSwap` - strony anonimowe zrzucone na swap

### 2. Zbiór roboczy vs zbiór rezydentny

- Zbiór rezydentny (resident set, RSS): strony procesu aktualnie obecne w pamięci fizycznej (RAM).
- Zbiór roboczy (working set): strony, z których proces aktywnie korzysta w bieżącym oknie czasowym (minimum potrzebne w RAM, by uniknąć thrashingu).

### 3. Skrypt sumujący `VmSize` i `VmRSS`

```bash
python3 zad4.py
```

### 4. Czemu suma `VmRSS` != `used memory` z `vmstat -s`

- Zawyża `VmRSS`: strony współdzielone (biblioteki typu `libc`, wspólny kod, `shm`, CoW po `fork`) są zliczane osobno dla każdego procesu, choć w RAM-ie siedzą raz.
- Pomija `VmRSS`: pamięć jądra (slab, bufory, sterowniki, tablice stron) oraz niepowiązany z procesami page cache.
