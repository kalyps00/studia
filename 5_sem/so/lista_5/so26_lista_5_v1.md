# Systemy operacyjne 

Lista zadań nr 5 

Na zajęcia 17-19 listopada 2026 

Należy przygotować się do zajęć czytając następujące materiały: 

- [1, rozdziały 3, 4 i 5], 

- [2, rozdziały 4, 5, 18 i 44], 

- [3, rozdziały 4.1, 4.2, 10.6], 

- [4, rozdział 39]. 

**UWAGA!** W trakcie prezentacji należy być gotowym do zdefiniowania pojęć oznaczonych **wytłuszczoną** czcionką. 

**Zadanie 1.** Uruchom **potok** (ang. _pipeline_ ) « `ps -ef | grep sh | wc -l > cnt` » w powłoce utworzonej przy pomocy polecenia « `strace -o pipeline.log -f dash` ».<sup>1</sup> Na podstawie zawartości pliku « `pipeline.log` » opisz jak powłoka realizuje funkcje łączenia procesów **rurami** (ang. _pipe_ ) i wykonuje przekierowanie **standardowego wyjścia** do pliku. W szczególności wskaż które procesy i w jakiej kolejności będą wołały następujące wywołania systemowe: [`openat(2)`](http://man7.org/linux/man-pages/man2/openat.2.html) z flagą « `O_CREAT` » (realizuje `creat(2)` ), [`dup2(2)`](http://man7.org/linux/man-pages/man2/dup2.2.html) , [`pipe(2)`](http://man7.org/linux/man-pages/man2/pipe.2.html) , [`close(2)`](http://man7.org/linux/man-pages/man2/close.2.html) , [`clone(2)`](http://man7.org/linux/man-pages/man2/clone.2.html) (realizuje `fork(2)` ) i [`execve(2)`](http://man7.org/linux/man-pages/man2/execve.2.html) . Zwróć szczególną uwagę na to kiedy powłoka tworzy rury i kiedy są zamykane ich poszczególne końce. 

**Zadanie 2.** Przyjrzyjmy się raz jeszcze plikowi « `pipeline.log` » z poprzedniego zadania. Zauważ, że wszystkie procesy należące do potoku muszą zostać umieszczone w jednej grupie procesów. Wskaż kiedy powłoka tworzy nową grupę procesów i jak umieszcza tam procesy realizujące potok. Przeczytaj [2, 34.2] i wyjaśnij czemu dla każdego podprocesu wywołanie [`setpgid(2)`](http://man7.org/linux/man-pages/man2/setpgid.2.html) jest robione zarówno w procesie powłoki jak i w procesie potomnym? Kiedy powłoka ustala grupę pierwszoplanową przy pomocy [`ioctl(2)`](http://man7.org/linux/man-pages/man2/ioctl.2.html) (realizuje `tcsetpgrp(3)` )? Na jakiej podstawie powłoka wyznacza kod wyjścia potoku? 

**Zadanie 3.** Czemu nie można czytać i modyfikować katalogów przy pomocy wywołań [`read(2)`](http://man7.org/linux/man-pages/man2/read.2.html) i [`write(2)`](http://man7.org/linux/man-pages/man2/write.2.html) ? Jakim wywołaniem systemowym można wczytać **rekord katalogu** (ang. _directory entry_ )? Dlaczego zawartość katalogu nie jest posortowana? Wyświetl **metadane** katalogu głównego « `/` » przy pomocy polecenia « `stat` », a następnie wyjaśnij z czego wynika podana liczba **dowiązań** (ang. _hard link_ )? 

**Zadanie 4.** W systemach uniksowych katalog to ciąg bajtów reprezentujący listy rekordów [`dirent(3)`](http://man.netbsd.org/dirent.3) . Na podstawie [3, rysunek 10.18]<sup>2</sup> przedstaw reprezentację katalogu, a następnie wyjaśnij jak przebiegają operacje usuwania i dodawania pliku. W pierwszym przypadku rozważ scenariusz, w którym w reprezentacji katalogu za lub przed usuwanym wpisem istnieją **nieużytki** . W drugim, kiedy w pliku katalogu nie udaje się znaleźć wystarczająco dużo miejsca na przechowanie wpisu. Jądro leniwie wykonuje operację **kompaktowania** na katalogach – kiedy opłaca się ją zrobić? 

**Zadanie 5.** Intencją autora poniższego kodu było użycie plików jako blokad międzyprocesowych. Istnienie pliku o podanej nazwie w systemie plików oznacza, że blokada została założona. Brak tegoż pliku oznacza, że blokadę można założyć. Niestety w poniższym kodzie jest błąd TOCTTOU<sup>3</sup> , który opisano również w [4, 39.17]. Zlokalizuj w poniższym kodzie wyścig i napraw go! Opowiedz jakie zagrożenia niesie ze sobą taki błąd. 

> 1 `#include "csapp.h"` 

- 2 

> 3 `bool f_lock(const char *path) {` 4 `if (access(path, F_OK) == 0)` 

> 5 `return false;` 

> 1Można użyć innej powłoki, jednakże może to spowodować większe skomplikowanie zadania, ze względu na większą liczbę wywołań systemowych. Przykładowo, to samo polecenie w « `bash` » generuje ponad 3 razy więcej wywołań. 

> 2W wersji angielskiej jest to rysunek 10-32. 

> 3 https://www.usenix.org/legacy/event/fast05/tech/full_papers/wei/wei.pdf 

- 6 `(void)Open(path, O_CREAT|O_WRONLY, 0700);` 

- 7 `return true;` 

- 8 `}` 9 

10 `void f_unlock(const char *path) {` 

11 `Unlink(path);` 12 `}` 

**Wskazówka:** Przeczytaj komentarze do flagi « `O_CREAT` » w podręczniku do [`open(2)`](http://mdoc.su/f/2/open) . 

**Zadanie 6.** Jak zrealizować poniższe scenariusze wykorzystując flagi wywołania systemowego [`open(2)`](http://man7.org/linux/man-pages/man2/open.2.html) ? 

- Dopisywanie do pliku komunikatów diagnostycznych z wielu procesów z uniknięciem wyścigów. 

- Nowy program nie może otrzymać otwartego pliku od procesu, który wywołał [`execve(2)`](http://man7.org/linux/man-pages/man2/execve.2.html) . 

- Umożliwiamy otworzenie nowego pliku dopiero wtedy, gdy zakończymy do niego zapis. 

- Istnienie danego pliku wyraża fakt założenia blokady na zasób współdzielony przez procesy. 

Ściągnij ze strony przedmiotu archiwum « `so26_lista_5.tar.gz` », następnie rozpakuj i zapoznaj się z dostarczonymi plikami. **UWAGA!** Można modyfikować tylko te fragmenty programów, które zostały oznaczone w komentarzu napisem « `TODO` ». 

**Zadanie 7.** Program « `leaky` » symuluje aplikację, która posiada dostęp do danych wrażliwych. Pod deskryptorem pliku o nieustalonym numerze kryje się otwarty plik « `mypasswd` ». W wyniku normalnego działania « `leaky` » uruchamia zewnętrzny program « `innocent` » dostarczony przez złośliwego użytkownika. 

Uzupełnij kod programu « `innocent` », aby przeszukał otwarte deskryptory plików, a następnie przepisał zawartość otwartych plików do pliku « `/tmp/hacker` ». Zauważ, że pliki zwykłe posiadają **kursor** . Do pliku wyjściowego należy wpisać również numer deskryptora pliku i ścieżkę do pliku, tak jak na poniższym wydruku: 

- 1 `File descriptor 826 is '/home/cahir/lista_4/mypasswd' file!` 

2 `cahir:...:0:0:Krystian Baclawski:/home/cahir:/bin/bash` 

Żeby odnaleźć nazwę pliku należy wykorzystać zawartość katalogu « `/proc/self/fd` » opisaną w [`procfs(5)`](http://man7.org/linux/man-pages/man5/procfs.5.html) . Potrzebujesz odczytać plik docelowy odpowiedniego **dowiązania symbolicznego** przy pomocy [`readlink(2)`](http://man7.org/linux/man-pages/man2/readlink.2.html) . 

Następnie napraw program « `leaky` » – zakładamy, że nie może on zamknąć pliku z wrażliwymi danymi. Wykorzystaj [`fcntl(2)`](http://man7.org/linux/man-pages/man2/fcntl.2.html) do ustawienia odpowiedniej flagi deskryptora wymienionej w [`open(2)`](http://man7.org/linux/man-pages/man2/open.2.html) . 

Zainstaluj pakiet « `john` » (John The Ripper<sup>4</sup> ). Następnie złam hasło znajdujące się w pliku, który wyciekł w wyniku podatności pozostawionej przez programistę, który nie przeczytał uważnie podręcznika do [`execve(2)`](http://man7.org/linux/man-pages/man2/execve.2.html) . 

**Wskazówka:** Procedura « `dprintf` » drukuje korzystając z deskryptora pliku, a nie struktury « `FILE` ». 

**Zadanie 8.** Uruchom program « `mkholes` », a następnie odczytaj **metadane** pliku « `holes.bin` » przy pomocy polecenia [`stat(1)`](http://man7.org/linux/man-pages/man1/stat.1.html) . Wszystkie pola struktury « `stat` » są opisane w [`stat(3type)`](http://man7.org/linux/man-pages/man3type/stat.3type.html) . Oblicz faktyczną objętość pliku na podstawie liczby używanych bloków « `st_blocks` » i rozmiaru pojedynczego bloku « `st_blksize` » systemu pliku. Czemu liczba używanych bloków jest mniejsza od tej wynikającej z objętości pliku z pola « `st_size` »? Czemu jest większa od liczby faktycznie używanych bloków zgłaszanych przez « `mkholes` »? Wyjaśnij to zjawisko na podstawie [1, 3.6]. 

**Wskazówka:** Przed zrobieniem « `stat` » warto wykonać « `sync holes.bin` », by wymusić zapis na dysk. Spowoduje to bardziej deterministyczne wyjście. 

**Wskazówka 2:** Na ext4 dane mogą być przechowywane w [przedziałach bloków](https://www.reddit.com/r/linuxquestions/comments/ry2mdp/comment/hrm9exj/?utm_source=share&utm_medium=web3x&utm_name=web3xcss&utm_term=1&utm_content=share_button)<sup>5</sup> (ang. _extents_ ). 

> 4 https://www.openwall.com/john/ 

> 5 https://www.reddit.com/r/linuxquestions/comments/ry2mdp/comment/hrm9exj/?utm_source=share&utm_medium=web3x&utm_name=web3xcss&utm_term=1&utm_content=share_button 

## **Literatura** 

- [1] „ _Advanced Programming in the UNIX Environment_ ” W. Richard Stevens, Stephen A. Rago Addison-Wesley Professional; 3rd edition; 2013 

- [2] „ _The Linux Programming Interface: A Linux and UNIX System Programming Handbook_ ” Michael Kerrisk 

No Starch Press; 1st edition; 2010 

- [3] „ _Systemy operacyjne_ ” Andrew S. Tanenbaum, Herbert Bos Helion; wydanie czwarte; 2015 

- [4] „ _Operating Systems: Three Easy Pieces_ ” Remzi H. Arpaci-Dusseau and Andrea C. Arpaci-Dusseau https://pages.cs.wisc.edu/~remzi/OSTEP/ 

