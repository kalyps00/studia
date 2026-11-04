# Systemy operacyjne 

Lista zadań nr 4 

Na zajęcia 3–5 listopada 2026 

Należy przygotować się do zajęć czytając następujące materiały: 

- [Linux Device Drivers](https://lwn.net/Kernel/LDD3/)<sup>12</sup> , Jonathan Corbet, Alessandro Rubini, Greg Kroah-Hartman, wydanie trzecie, przedziały stron: [5, 8], [43, 49], [397, 407] 

- Essential Linux Device Drivers, Sreekrishnan Venkateswaran, 2008: rozdział 4, podsekcje ”Udev” i ”Hotplug and Coldplug” 

- [1, rozdziały 3, 4 i 5], 

- [2, rozdziały 4, 5, 18 i 44], 

- [3, rozdziały 4.1, 4.2, 10.6], 

- [4, rozdział 39]. 

**UWAGA!** W trakcie prezentacji należy być gotowym do zdefiniowania pojęć oznaczonych **wytłuszczoną** czcionką. 

**Zadanie 1.** Na podstawie rozdziału 1. LDD, wymień 3 główne rodzaje sterowników w Linuksie i wyjaśnij, czym się one charakteryzują. Dla każdego rodzaju podaj 3 przykłady urządzeń obsługiwanych przez takie sterowniki. Zademonstruj, jak przy pomocy polecenia « `ls` » ustalić, czy dany plik reprezentuje urządzenie, a jak tak, to jakiego typu. 

Wyjaśnij powody, dla których we FreeBSD zrezygnowano z posiadania **urządzeń blokowych** i czemu zastąpiono je **urządzeniami znakowymi** . 

**Zadanie 2.** Wyjaśnij, czym jest **major** i **minor** . Jakie jest ich znaczenie? W jaki sposób są one przydzielane do urządzeń? Dlaczego alokacja statyczna była postrzegana w przeszłości jako wygodniejsza? 

**Zadanie 3.** Do czego służy « `mknod` »? Wyjaśnij, dlaczego tworzenie urządzeń z pomocą tego polecenia było problematyczne. Następnie, na podstawie dokumentacji i źródeł NetBSD,<sup>345</sup> krótko opisz, w jaki sposób pliki urządzeń są tworzone w tym systemie. 

W wybranym przez ciebie katalogu stwórz plik o nazwie « `losowe_dane` » z użyciem « `mknod` », tak by działał on analogicznie jak « `/dev/random` ». 

**Wskazówka:** Upewnij się, że tworzysz plik w poddrzewie katalogów zamontowanym bez opcji « `nodev` ». 

**Zadanie 4.** Opisz, w jaki sposób « `udev` » automatyzuje proces tworzenia urządzeń na Linuksie. Przy pomocy « `udevadm info` » wyświetl informacje o Twoim dysku. Następnie wybierz kilka – twoim zdaniem – najważniejszych informacji i pokrótce je omów. Napisz regułę, która doda symlink « `moj-dysk` » do tego dysku. 

Jaki jest odpowienik udev-a na FreeBSD? 

**Wskazówka:** Możesz zademonstrować, że twoja reguła działa przy pomocy « `udevadm test` », nie musisz restartować udeva. 

**Zadanie 5.** Do czego służy wywołanie systemowe [`ioctl(2)`](http://man.netbsd.org/ioctl.2) ? Zauważ, że stosowane jest głównie do plików **urządzeń znakowych** lub **blokowych** . Na podstawie [ioctl based interfaces](https://www.kernel.org/doc/html/v6.1/driver-api/ioctl.html)<sup>6</sup> wyjaśnij znaczenie drugiego i trzeciego parametru wywołania `ioctl` . 

> 1 https://lwn.net/Kernel/LDD3/ 

> 2w skrócie: LDD 

> 3 https://man.netbsd.org/makedev.8 

> 4 https://man.netbsd.org/NetBSD-11.x-BRANCH/mknod.8 

> 5 https://github.com/IIJ-NetBSD/netbsd-src/blob/2c652fd2374f98a6d98182465dcf2350c0a8569f/etc/MAKEDEV.tmpl#L803 

> 6 https://www.kernel.org/doc/html/v6.1/driver-api/ioctl.html 

Na podstawie [kodu jądra](https://github.com/NetBSD/src)<sup>78</sup> NetBSD znajdź definicje operacji « `DIOCEJECT` », « `KIOCTYPE` » i « `SIOCGIFCONF` », a następnie wytłumacz co one robią. 

Zapoznaj się i zreferuj krytykę interfejsu plików oraz interfejsu `ioctl` przedstawioną w: 

- „ _[`ioctl` and_ _`fcntl` Are an Embarrassment](http://www.catb.org/~esr/writings/taoup/html/ch20s03.html)_ ”<sup>9</sup> 

- [Kernel Summit 2006: The ioctl() interface](https://lwn.net/Articles/191653/)<sup>10</sup> 

- [ioctl() forever](https://lwn.net/Articles/897202/)?<sup>11</sup> 

**Zadanie 6.** Na podstawie dokumentacji [`ioctl_xfs_exchange_range(2)`](http://man7.org/linux/man-pages/man2/ioctl_xfs_exchange_range.2.html) oraz [`ioctl_xfs_fscounts(2)`](http://man7.org/linux/man-pages/man2/ioctl_xfs_fscounts.2.html) , zademonstruj użycie polecenia [`ioctl(2)`](http://man7.org/linux/man-pages/man2/ioctl.2.html) do komunikacji z modułami jądra (w tym przypadku odpowiadającym za obsługę systemu pliku XFS). W tym celu stwórz testowy system plików XFS: 

- 1 `truncate -s 320M plik_fs` 

- 2 `sudo losetup -f --show plik_fs` 

- 3 `mkdir /tmp/punkt_m` 

- 4 `sudo mkfs -t xfs /dev/loop0 # zamień loop0 na urządzenie zwrócone przez losetup` 

- 5 `sudo mount /dev/loop0 /tmp/punkt_m` 

Następnie napisz program, który z użyciem « `ioctl` »: 

1. wyświetli liczbę wolnych bloków w tym systemie plików, 

2. zamieni zawartość dwóch plików. 

**Wskazówka:** Należy użyć `#include <xfs/xfs.h>` , nagłówek `#include <xfs/xfs_fs.h>` z dokumentacji może nie działać. 

**Wskazówka 2:** « `ioctl_xfs_fscounts` » oczekuje deskryptora plików wskazującego na punkt montażu systemu plików XFS (czyli w przykładzie na « `/tmp/punkt_m` »). 

## **Literatura** 

- [1] „ _Advanced Programming in the UNIX Environment_ ” W. Richard Stevens, Stephen A. Rago 

   - Addison-Wesley Professional; 3rd edition; 2013 

- [2] „ _The Linux Programming Interface: A Linux and UNIX System Programming Handbook_ ” Michael Kerrisk 

No Starch Press; 1st edition; 2010 

- [3] „ _Systemy operacyjne_ ” Andrew S. Tanenbaum, Herbert Bos 

   - Helion; wydanie czwarte; 2015 

- [4] „ _Operating Systems: Three Easy Pieces_ ” Remzi H. Arpaci-Dusseau and Andrea C. Arpaci-Dusseau https://pages.cs.wisc.edu/~remzi/OSTEP/ 

> 7 https://github.com/NetBSD/src 

> 8Możesz wykorzystać w tym celu internetową przeglądarkę https://nxr.netbsd.org/ (jeśli akurat będzie działała, czasami bowiem zwraca błędy HTTP 504). 

> 9 http://www.catb.org/~esr/writings/taoup/html/ch20s03.html 

> 10 https://lwn.net/Articles/191653/ 

> 11 https://lwn.net/Articles/897202/ 

