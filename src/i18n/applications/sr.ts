import type { TextesApplications } from '../../data/applications';

/** Tekstovi aplikacija na srpskom (latinica). */
export const applicationsSr: TextesApplications = {
  gitsune: {
    traduction: 'lisica',
    embleme: 'Kitsune-men, maska lisice sa japanskih festivala.',
    categorie: 'Git klijent',
    accroche: 'Elegantan i brz Git klijent: vizuelna jasnoća GitKrakena, efikasnost Forka.',
    description:
      'Gitsune objedinjuje istoriju, indeksiranje, konflikte, pull requestove i issue-e u brzom interfejsu, čak i na desetinama hiljada komitova. Git je ugrađen: ništa drugo ne treba instalirati.',
    points: [
      {
        titre: 'Graf komitova',
        texte:
          'Obojen po granama, sa avatarima, tagovima i stashevima; učitava se po stranicama da ostane gladak i na desetinama hiljada komitova.',
      },
      {
        titre: 'Indeksiranje po blokovima',
        texte:
          'Fajl po fajl ili blok po blok, diff u liniji ili uporedo sa isticanjem sintakse; pojedinačno izabrane linije (uskoro).',
      },
      {
        titre: 'Pull requestovi i issue-i',
        texte:
          'PR-ovi na GitHubu, Azure DevOpsu i GitLabu sa pregledima i CI-jem; issue-i i table, uključujući Bitbucket; kompletan pregled u Gitsuneu (uskoro).',
      },
      {
        titre: 'Više naloga i SSH',
        texte:
          'Jedan nalog po repozitorijumu, tokeni u sistemskom privesku ključeva, ed25519 ključevi; Microsoft prijava za Azure DevOps (uskoro).',
      },
      {
        titre: 'Potpisani i uređeni komitovi',
        texte:
          'Potpisivanje OpenPGP, SSH ili X.509, vođeni Conventional Commits, zaštićene grane i zajednička pravila za sve vaše repozitorijume.',
      },
      {
        titre: 'Hookovi i skillovi tima',
        texte:
          'Gotovi šabloni hookova, izvori koje tim deli, uputstva i skillovi asistenata za kod uređeni na licu mesta.',
      },
    ],
    legendes: ['Graf komitova i detalji komita', 'Pull requestovi, uključujući nizove PR-ova'],
    presentation: [
      'Gitsune je za one koji dane provode u Gitu: programere, zadužene za izdanja, timove koji žongliraju između GitHuba, Azure DevOpsa i GitLaba. Svaki repozitorijum se otvara u svojoj kartici, sa grafom, granama i izmenama pred očima, a prikaz „Moj rad” okuplja grane za slanje i pull requestove sa svih vaših naloga (uskoro).',
      'Svakog dana štedi skakanje tamo-amo: indeksira se jedan blok umesto celog fajla, konflikt se rešava bez spoljnog editora, pregledi i CI provere prate se bez otvaranja pregledača. Rizični potezi, poput brisanja zaštićene grane ili prinudnog slanja na nju, uvek traže potvrdu.',
      'Brz i lokalan: mehanizam u Rustu ima ugrađen Git, ništa drugo ne treba instalirati, a tokeni miruju u sistemskom privesku ključeva. Opcione AI pomoći, podrazumevano isključene, predlažu poruku komita ili pregledaju diff, uz Claude, ChatGPT, Gemini, Copilot ili lokalni model. Doterane teme, visok kontrast, ugrađena pomoć na tri jezika.',
    ],
    fonctions: [
      {
        titre: 'Moj rad, sa svih naloga',
        texte:
          'Jedan prikaz okuplja grane vaših repozitorijuma koje čekaju slanje, vaše otvorene pull requestove i preglede koji se od vas traže, na GitHubu, GitLabu i Azure DevOpsu. PR se otvara pravo u pregled u svom lokalnom klonu.',
        puces: [
          'Slanje tekuće grane jednim klikom',
          'Obaveštenje o novim zahtevima za pregled',
          'Pull requestovi cele organizacije, filtrirani',
        ],
        legende: 'Prikaz „Moj rad”: grane za slanje levo, pull requestovi sa dva naloga desno.',
      },
      {
        titre: 'Pregled PR-a na licu mesta',
        texte:
          'Razgovor, niti diskusije i diff svih fajlova prikazuju se u Gitsuneu. Komentarišite liniju, označite fajl kao pregledan, pa završite pregled: komentar, odobrenje ili zahtev za izmene, sve odlazi odjednom.',
        puces: [
          'Diff u liniji ili uporedo, kao stablo',
          'Komentari na čekanju do kraja pregleda',
          'GitLab merge requestovi i Azure DevOps PR-ovi',
        ],
        legende: 'Pregled pull requesta: diff fajla i nit diskusije na njegovoj liniji.',
      },
      {
        titre: 'Pažljivo sastavljeni komitovi',
        texte:
          'Indeksirajte ceo fajl ili samo neke njegove blokove, odbacite one kojima tu nije mesto, pa napišite poruku proverenu po konvenciji repozitorijuma pre komita, ili komita i slanja odjednom.',
        puces: [
          'Linije birane jedna po jedna u diffu (uskoro)',
          'Tip Conventional Commits dopunjen sa tastature',
          'Provera pravopisa, amend i potpisivanje',
        ],
        legende: 'Tri linije izabrane u diffu fajla, sa porukom komita prepoznatom kao ispravnom.',
      },
      {
        titre: 'Blame i istorija linije',
        texte:
          'Blame prikazuje autora, komit i starost svakog bloka linija; klik otvara karticu komita sa pull requestom iz kog potiče. Vreme se vraća korak po korak, sve do verzije koja je napravila liniju.',
        puces: [
          'Blame pre komita, uz praćenje preimenovanja',
          'Istorija fajla, učitana po stranicama',
          'Linije koje još nisu komitovane označene',
        ],
        legende: 'Blame fajla i kartica komita, sa pull requestom iz kog potiče.',
      },
      {
        titre: 'Konflikti rešeni na licu mesta',
        texte:
          'Kada se merge, rebase ili cherry-pick zaustavi, traka to javlja, a pomoćnik prolazi kroz konflikte jedan po jedan: naša, njihova, obe ili osnovna verzija, uz rezultat koji se može ručno menjati.',
        puces: [
          'Nastavak, preskakanje ili prekid tekuće operacije',
          'Ili spoljni alat: WinMerge, Meld, KDiff3…',
          'Fajl indeksiran čim se označi kao rešen',
        ],
        legende: 'Pomoćnik za rešavanje konfliktnog merge-a, sa obe verzije zadržane u rezultatu.',
      },
    ],
  },
  datanuki: {
    traduction: 'rakunopas',
    embleme: 'Tanuki sa listom kojim se, u pričama, preobražava.',
    categorie: 'Klijent za baze podataka',
    accroche: 'Brz i elegantan klijent za baze podataka, naslednik SQL Developera.',
    description:
      'Sedam baza i Salesforce iza jednog interfejsa: SQL radni listovi, planovi izvršavanja, poređenje šema, dizajn tabela, dijagrami i Entity Framework. Lozinke ostaju u sistemskom privesku ključeva.',
    points: [
      {
        titre: 'Sedam baza, plus Salesforce',
        texte:
          'SQL Server, PostgreSQL, Oracle, MySQL, MariaDB, SQLite i DuckDB uz mehanizam napisan u Rustu, plus Salesforce samo za čitanje.',
      },
      {
        titre: 'SQL radni listovi',
        texte:
          'Dovršavanje prema klauzuli, spojevi predloženi na osnovu stranih ključeva, isečci za popunjavanje, .sql fajlovi u svom kodiranju.',
      },
      {
        titre: 'Planovi izvršavanja',
        texte:
          'Procenjeni ili stvarni, normalizovani za svaku bazu: puna skeniranja, vruće tačke i pogrešne procene su objašnjeni.',
      },
      {
        titre: 'Dizajn i dijagrami',
        texte:
          'Tabele i pogledi pravljeni bez pisanja DDL-a, veze iscrtane mišem, izvoz u PNG, SVG ili skriptu.',
      },
      {
        titre: 'Uredne konekcije',
        texte:
          'Fascikle, oznake i boje; preuzete iz SQL Developera, DBeavera, DataGripa, SSMS-a ili pgAdmina, i proverene sve odjednom.',
      },
      {
        titre: 'Tajne u privesku ključeva',
        texte:
          'Lozinke i AI ključevi ostaju u sistemskom privesku ključeva; prenos na drugi računar ide kroz šifrovan fajl.',
      },
    ],
    legendes: [
      'Početna strana i konekcije',
      'Dijagram tabela i njihovih veza',
      'Plan izvršavanja SQL Server upita',
    ],
    presentation: [
      'Datanuki je namenjen svima koji dane provode u bazama podataka: programerima, administratorima, analitičarima. SQL Server u kancelariji, PostgreSQL na projektu, stara Oracle baza koju treba održavati, DuckDB fajl za brzu analizu, pogled na Salesforce podatke: sve se otvara u istom prozoru, istim pokretima.',
      'U svakodnevnom radu ne smeta. Kartice i radni listovi vraćaju se pri sledećem pokretanju; konekcije, preuzete u nekoliko klikova iz prethodnog alata, slažu se po fasciklama i oznakama, produkcija crvenom. A pre isporuke poredi test okruženje sa produkcijom, pa napiše skriptu koja ih ponovo usklađuje.',
      'Njegov duh je duh SQL Developera, samo lakši. Mehanizam napisan u Rustu izvršava upite, interfejs nosi Darcula, Nord ili sopstvene boje, a paneli se usidravaju kao u Visual Studiju. AI pomoćnici, neobavezni i podrazumevano isključeni, pišu ili objašnjavaju upit a da nikad ne vide podatke. Datanuki govori francuski, engleski i srpski.',
    ],
    fonctions: [
      {
        titre: 'Poređenje dve šeme',
        texte:
          'Test okruženje naspram produkcije: Datanuki paralelno čita dve šeme i pokazuje šta se razlikuje, od kolona i indeksa do koda pogleda i rutina, jedno pored drugog. I podaci se porede, red po red, po ključu.',
        puces: [
          'Skripta za sinhronizaciju pregleda se pre izvršavanja',
          'Preimenovani indeksi i komentari uzeti u obzir',
          'Redovi se čitaju u toku sa obe strane',
        ],
        legende:
          'Poređenje demo PostgreSQL baza, test i produkcija: funkcija order_total, različita između A i B, prikazana jedno pored drugog.',
      },
      {
        titre: 'Mreža kao tabela u Excelu',
        texte:
          'Bez diranja upita, rezultati se grupišu u odeljke koji se sklapaju, boje prema vrednostima i sabiraju u podnožju kolone, sa međuzbirovima. Jedan klik ih pretvara u grafikon, ili u mapu za geopodatke.',
        puces: [
          'Podaci izmenjeni na licu mesta, skripta pre primene',
          'Dva rezultata upoređena, izmenjene ćelije istaknute',
          'Izvoz u Excel i CSV, svi redovi',
        ],
        legende:
          'Porudžbine iz demo PostgreSQL baze grupisane po zemlji: obojeni statusi, trake podataka na iznosu i zbirovi u podnožju mreže.',
      },
      {
        titre: 'Oracle skripte kao u SQL*Plusu',
        texte:
          'SQL*Plus skripte se izvršavaju takve kakve jesu: PROMPT se ispisuje u konzoli, promenljive zamene traže se kada nedostaju, a skripte pozvane sa @fajl izvršavaju se redom, sa svojim argumentima.',
        puces: [
          'Podržani DEFINE, ACCEPT, VARIABLE i PRINT',
          'SPOOL izlaz oblikovan pomoću COLUMN i SET',
          'PL/SQL greške kompajliranja sa redom i kolonom',
        ],
        legende:
          'SQL*Plus skripta na demo Oracle bazi: konzola prikazuje PROMPT redove, upite sa zamenjenim promenljivama i trajanje svake naredbe.',
      },
      {
        titre: 'Aktivnost servera uživo',
        texte:
          'Dugme pored zvonceta prikazuje sesije otvorenog servera: korisnika, računar, program, upit u toku i čekanje. Blokirane sesije i one koje ih blokiraju odmah se uočavaju; spisak se osvežava na svakih pet sekundi.',
        puces: [
          'Otkazan upit ili zatvorena sesija, uz potvrdu',
          'Upit sesije otvoren u radnom listu',
          'PostgreSQL, SQL Server, Oracle, MySQL i MariaDB',
        ],
        legende:
          'Demo SQL Server baza: sesija 52 blokira dve druge sesije, označene crvenom iznad rezultata radnog lista.',
      },
      {
        titre: 'Od šeme do Entity Frameworka',
        texte:
          'Datanuki pravi EDMX model za Entity Framework 6 sa njegovim T4 šablonima, ili EF Core kod kao dotnet ef dbcontext scaffold. Ažuriranje iz baze čuva preimenovanja napravljena u Visual Studiju.',
        puces: [
          'Funkcije i procedure kao metode konteksta',
          'Dijagram napravljen iz postojećeg EDMX-a',
          'EDMX fajlove proverava sam Entity Framework 6',
        ],
        legende:
          'Prozor Entity Framework: pravljenje EDMX-a sa tri označene funkcije i procedure i T4 šablonima Visual Studija.',
      },
    ],
  },
  loginu: {
    traduction: 'pas',
    embleme: 'Šiba detektiv koji prati trag ispod svog kariranog šešira.',
    categorie: 'Pregledač logova',
    accroche: 'Pregledač logova koji prati trag: brz, u realnom vremenu i sa više izvora.',
    description:
      'Loginu čita vaše fajlove na mestu, čak i od više gigabajta, prepoznaje njihov format i prikazuje nove redove uživo. Fajlovi i tokovi primljeni preko mreže spajaju se na jednu vremensku liniju.',
    points: [
      {
        titre: 'Zaista brz',
        texte: 'Oko 150 MB/s pri učitavanju, pretraga kroz 3 miliona redova za 0,2 s.',
      },
      {
        titre: 'U realnom vremenu',
        texte:
          'Ponovo se čitaju samo dodati bajtovi; rotacija i skraćivanje se prepoznaju, novi fajlovi praćene fascikle se dodaju.',
      },
      {
        titre: 'Prikazi sa više izvora',
        texte:
          'Fajlovi spojeni i sortirani po vremenu, filter ±5 s oko događaja, korelacija po identifikatoru.',
      },
      {
        titre: 'Prepoznati formati',
        texte:
          'Četrdesetak njih: log4j, Serilog, NLog, JSON, journald, IIS, Kubernetes, syslog, ERRORLOG SQL Servera…',
      },
      {
        titre: 'Logovi preko mreže',
        texte:
          'HTTP kompatibilan sa Seq-om, UDP, syslog i OpenTelemetry: svaki pošiljalac postaje tok koji se spaja sa vašim fajlovima.',
      },
      {
        titre: 'Filteri i formatiranje',
        texte:
          'Filteri po koloni, kolone izdvojene regexom, uslovno formatiranje celog reda ili samo ćelije.',
      },
    ],
    legendes: [
      'Dva izvora spojena na jednu vremensku liniju',
      'Detalji događaja i njegova korelacija',
    ],
    presentation: [
      'Loginu je za one koji dane provode u logovima: programere, timove za održavanje, podršku. Otvorite fajl, fasciklu ili tok primljen preko mreže i sve se odmah prikazuje, čak i fajlovi od više gigabajta. Format se prepoznaje sam, nivoi se usklađuju, a novi redovi stižu dok čitate.',
      'U svakodnevnom radu štedi žongliranje između terminala: fajlovi više servisa spajaju se na jednu vremensku liniju, zahtev se prati od servisa do servisa po svom identifikatoru, a isti prozor prikazuje OpenTelemetry tragove, CPU profile i SQL upite. Paneli se usidre gde želite, kao u Visual Studiju, a radni prostori se dele sa timom.',
      'Sve se dešava na vašem računaru: mehanizam u Rustu, doteran interfejs, svetle, tamne i teme visokog kontrasta, prečice prilagođene svakom sistemu. AI asistenti su opcioni i podrazumevano isključeni. A kada tim više voli pregledač, Loginu server objavljuje isti interfejs na zajedničkoj mašini.',
    ],
    fonctions: [
      {
        titre: 'Filtriranje, grupisanje, obeleživači',
        texte:
          'Pretraga celog teksta ili regexom sa isticanjem, grupisanje po loggeru, izvoru ili nivou: milioni redova svode se na suštinu, a obeleživači, postavljeni kao tačke prekida, jednim potezom vas vraćaju do njih.',
        puces: [
          'Usklađeni nivoi: INFO, Information i info zajedno',
          'Obojeni obeleživači s beleškama, sačuvani u radnom prostoru',
          'Greške dodate u obeleživače, pregled bez filtriranja tabele',
        ],
        legende:
          'Logovi grupisani po loggeru, istaknuta pretraga „user=“ i tri obeleživača na panelu Obeleživači.',
      },
      {
        titre: 'Praćenje zahteva',
        texte:
          'Loginu povezuje događaje iz više fajlova i servisa preko njihovog identifikatora korelacije. Uz OpenTelemetry, panel Trag razvija kaskadu zahteva: ugnežđeni spanovi na vremenskoj liniji, logovi na svom trenutku, istaknuta kritična putanja.',
        puces: [
          '„Prati ovaj identifikator“ filtrira sve izvore',
          'Tragovi i logovi primljeni preko OTLP/HTTP, tok po servisu',
          'HAR zahtevi pregledača povezani sa logovima servera',
        ],
        legende:
          'Panel Trag razvija neuspeli zahtev POST api/payments: tri SQL upita na vremenskoj liniji, spanovi sa greškom šrafirani.',
      },
      {
        titre: 'Gde odlazi vreme',
        texte:
          'Panel Profil sabira spanove izabranog perioda, ili stekove CPU profila, u flame graph i stablo poziva. .NET profajler uživo se kači na aplikaciju bez njenog ponovnog pokretanja i bez administratorskih prava.',
        puces: [
          'Prepoznati speedscope, Chrome trace i .cpuprofile profili',
          'Ukupno vreme, sopstveno vreme i broj poziva',
          'Endpointi: prosek, p50, p95 i stopa grešaka',
        ],
        legende:
          'Flame graph demo CPU profila: kontroleri, servisi i SQL pozivi jednog API-ja, širina srazmerna vremenu.',
      },
      {
        titre: 'Od loga do baze',
        texte:
          'SQL upit pronađen u logu, ili poslat iz Entity Frameworka bez izmene aplikacije, prikazuje se formatiran i obojen. Loginu ga izvršava na SQL Serveru, PostgreSQL-u ili Oracleu, sa unapred popunjenim parametrima, i prikazuje njegov plan izvršavanja.',
        puces: [
          'Izmene se podrazumevano poništavaju (ROLLBACK)',
          'Procenjeni ili stvarni plan, najskuplja operacija označena',
          'Datanuki konekcije ponuđene, bez ponovnog unosa',
        ],
        legende:
          'Dijalog za izvršavanje: upit i parametar preuzeti iz loga, stvarni PostgreSQL plan, najskuplja operacija označena plamenom.',
      },
      {
        titre: 'Opcioni AI asistenti',
        texte:
          'Podrazumevano isključeni, AI asistenti objašnjavaju događaj, pretvaraju zahtev na prirodnom jeziku u proverene filtere i analiziraju greške jednog prikaza: rezime, hronologija, verovatan uzrok, smernice, pa vaša pitanja.',
        puces: [
          'Claude, ChatGPT, Gemini, Copilot, lokalni model; OpenAI-kompatibilni (uskoro)',
          'Tajne podrazumevano maskirane pre slanja',
          'API ključevi u sistemskom privesku ključeva',
        ],
        legende:
          'Panel AI analiza sažima greške i upozorenja filtriranog prikaza (demo odgovor, bez dobavljača).',
      },
    ],
  },
  makeneko: {
    traduction: 'mačka',
    embleme: 'Maneki-neko, mačka koja donosi sreću, sa zlatnim zvoncem.',
    categorie: 'Automatizacija buildova',
    accroche: 'Automatizacija buildova u duhu Visual Build Pro-a, sa komandnom linijom za CI.',
    description:
      'Makeneko opisuje build kao stablo koraka, ili dijagram, sa makroima, uslovima i granama. Isti projekat radi u aplikaciji, u Jenkinsu, Bamboou ili Azure DevOps-u, ili kao samostalan program.',
    points: [
      {
        titre: 'Stablo ili dijagram',
        texte:
          'Uslovi, grane „Onda” i „Inače”, podređeni koraci, podrutine, petlje i koraci čišćenja koji se uvek izvršavaju.',
      },
      {
        titre: 'Paralelno izvršavanje',
        texte: 'Testovi, CodeQL i SonarQube uporedo, ili u pozadini do koraka „Čekaj”.',
      },
      {
        titre: 'Akcije za ceo ciklus',
        texte:
          'MSBuild, Visual Studio, .NET testovi, Git, SVN, NuGet, npm, SQL Server, potpisivanje koda, OpenAPI pozivi…',
      },
      {
        titre: 'Raspoređivanje i serveri',
        texte:
          'PsExec, WinRM, SSH, Web Deploy, IIS, Windows servisi, Robocopy, Docker, FTP i SFTP.',
      },
      {
        titre: 'Zaštićene tajne',
        texte:
          'Šifrovani trezor, Keeper, 1Password, Azure Key Vault ili AWS; nijedna tajna vrednost u logu.',
      },
      {
        titre: 'Kontinuirana integracija',
        texte:
          'Komandna linija: izlaz uživo ili u JSON-u, jasni izlazni kodovi, generisani Bamboo specs i Azure pipeline-ovi.',
      },
    ],
    legendes: [
      'Stablo koraka i build u toku',
      'Isti build kao dijagram',
      'Koraci koji se izvršavaju paralelno',
    ],
    presentation: [
      'Makeneko je namenjen onima koji prave desktop softver i žele čitljiv build: kompajliranje, testiranje, analiza, pakovanje pa raspoređivanje, korak po korak. Svaki korak ima ime, uslov i ponašanje u slučaju greške; na prvi pogled se vidi šta će se desiti, i šta se već desilo.',
      'Svakodnevno se pokreće ceo projekat ili njegov deo, izlaz se prati uživo, a kada neki korak zapne, postavi se tačka prekida da bi se bolje pogledao. Kad sve radi, build prelazi na server ili postaje program koji se može predati dalje. Opcioni AI pomoćnici, podrazumevano isključeni, umeju i da napišu skriptu ili objasne grešku.',
      'Duh je ostao onaj iz Visual Build Pro-a, čiji se .bld projekti otvaraju direktno, ali na Windowsu, macOS-u i Linuxu, sa Rust jezgrom koje dele aplikacija i komandna linija: build pokrenut na vašem računaru isti je onaj koji radi u Jenkinsu, Bamboou ili Azure DevOps-u.',
    ],
    fonctions: [
      {
        titre: 'Debager za build',
        texte:
          'Kao u Visual Studiju, tačka prekida pauzira build pre koraka, čak i pre provere njegovog uslova. Zatim se ide korak po korak, uz ulazak u grupu, podrutinu ili ugnežđeni projekat kada zatreba.',
        puces: [
          'Stek poziva do tekućeg koraka',
          'Praćenje: vidljivi makroi, promenjene vrednosti crvenom',
          'Tajne uvek skrivene, čak i u pauzi',
        ],
        legende:
          'Build pauziran na tački prekida unutar petlje: strelica na koraku „Comparer” i kartica Praćenje, gde su makroi promenjeni od prethodne pauze prikazani crvenom.',
      },
      {
        titre: 'Build pretvoren u program',
        texte:
          '„Izvezi kao konzolnu aplikaciju” pravi program koji pokreće build dvoklikom ili iz komandne linije, na računaru bez Makeneka: unutra su projekat, njegovi potprojekti i fajlovi koje koraci pominju.',
        puces: [
          'Iste opcije i izlazni kodovi kao makeneko run',
          'Šifrovani trezor i globalni koraci ugrađeni',
          'Izvoz odbijen dok je neka tajna nešifrovana',
        ],
        legende:
          'Prozor „Konzolna aplikacija” projekta Application .NET: tri ugrađena fajla (projekat, fajl koji koristi jedan korak, potprojekat) i odgovarajuća komanda makeneko pack.',
      },
      {
        titre: 'Upozorenja i bezbednosne analize',
        texte:
          'Korak „Obavesti” javlja kanalu Microsoft Teams, Slack, Discord, Google Chat ili Mattermost preko webhooka. Veracode i GitHub Advanced Security broje propuste ili upozorenja po ozbiljnosti i obaraju build na izabranom pragu.',
        puces: [
          'Upozorenje pri svakoj grešci, iz globalnih koraka',
          'Adresa webhooka nikad ne ide u izlaz',
          'SARIF izveštaj poslat u GitHub code scanning',
        ],
        legende:
          'Globalni koraci: upozorenje za Microsoft Teams koje se poziva pri svakoj grešci, sa skrivenom adresom webhooka, i u paleti analize Veracode i GitHub Advanced Security.',
      },
      {
        titre: 'Iz Visual Build Pro-a',
        texte:
          'Projekat .bld se otvara kao Makeneko projekat, sa izveštajem o uvozu koji se štiklira tokom ispravki. VBScript skripte iz Visual Build Pro-a rade bez izmena, a .bld se može i dalje prepustiti VisBuildCmd-u.',
        puces: [
          'Šifrovane vrednosti postaju tajni makroi za unos',
          'Uvlačenje koraka preneto kao podređeni koraci',
          'Globalni makroi i podrutine se takođe uvoze',
        ],
        legende:
          'Izveštaj o uvozu za „Publication web.bld”: šifrovana vrednost koju treba uneti, makro koji treba obezbediti, globalna podrutina koja ne postoji i zanemarena podešavanja.',
      },
      {
        titre: 'Ka nativnim pipeline-ovima',
        texte:
          'Projekat postaje Azure DevOps pipeline ili GitHub Actions workflow: svaki korak postaje nativni zadatak kad god je moguće, inače PowerShell skripta, a u krajnjem slučaju poziv Makeneka na agentu.',
        puces: [
          'Izveštaj: nativni, skripte, za doradu, namenski server',
          'VBScript preveden u čitljiv PowerShell',
          'Ceo folder .bld fajlova odjednom',
        ],
        legende:
          'Asistent za migraciju na Azure DevOps: agenti izabrani na osnovu analize i izveštaj koji razvrstava svaki korak i preporučuje namenski server.',
      },
    ],
  },
  snapitachi: {
    traduction: 'lasica',
    embleme: 'Itachi koji iskače iz selekcije u toku, šapama oslonjen na okvir.',
    categorie: 'Snimanje ekrana',
    accroche: 'Napredno snimanje ekrana, brzo i elegantno: laka alternativa SnagIt-u.',
    description:
      'Snapitachi teži trenutnom snimanju, potpunom uređivaču anotacija i biblioteci sa pretragom, bez ikakvog slanja u oblak. Prva verzija je u razvoju: njen temelj, munjevito otvaranje selekcije preko zamrznutog ekrana, već je na mestu i izmeren.',
    points: [
      {
        titre: 'Munjevito, izmereno',
        texte:
          'Od okidanja do zamrznutog, zatamnjenog ekrana: 57 ms na Windows-u, 116 ms na macOS-u, uz cilj od 150 ms.',
      },
      {
        titre: 'Svi predviđeni režimi',
        texte:
          'Ceo ekran, aktivni ekran, oblast, prozor, poslednja oblast i odloženo snimanje, na ekranima sa različitim DPI.',
      },
      {
        titre: 'Precizno do piksela',
        texte: 'Predviđeno: lupa, dimenzije uživo, pipeta i privlačenje uz ivice prozora.',
      },
      {
        titre: 'Anotacije bez oštećenja',
        texte:
          'Predviđeno: strelice, oblici, tekst, numerisani koraci, marker, isecanje i zamućivanje, izmenljivi i naknadno.',
      },
      {
        titre: 'Pravi fajlovi',
        texte:
          'Predviđeno: PNG fajlovi nazvani po vašem šablonu i lokalni indeks koji ih pronalazi posle nekoliko slova.',
      },
      {
        titre: 'Ništa ne izlazi',
        texte:
          'Bez naloga, bez telemetrije, bez udaljenih servisa: vaši snimci ne napuštaju vaš računar.',
      },
    ],
    legendes: [],
    presentation: [
      'Snapitachi je namenjen onima koji ceo dan snimaju ekran: za tiket, dokumentaciju, uputstvo ili pregled makete. Njegova prva verzija staje u jedno obećanje: jedna prečica, precizna selekcija, i slika je već u međuspremniku, spremna da je nalepite gde god vam treba.',
      'Razvoj je počeo od najtežeg dela: brzine. Sve se priprema pri pokretanju, pa se pri okidanju svaki ekran samo zamrzne i zatamni, bez stvaranja ičega novog. Izmeren na pravom hardveru pod Windows-om i macOS-om, ovaj temelj već ispunjava budžet od 150 ms. Selekcija, lupa i pipeta sada se grade na njemu.',
      'Zatim dolaze uređivač za strelice, numerisanje ili zamućivanje i biblioteka pravih fajlova, u fascikli po vašem izboru. Snapitachi će čekati u sistemskoj traci, gotovo bez potrošnje u mirovanju i bez ikakvog slanja preko mreže. Windows, macOS i Linux X11 ciljani su u potpunosti; za Wayland je predviđen jednostavniji režim.',
    ],
    fonctions: [
      {
        titre: 'Zamrznut ekran za tren oka',
        texte:
          'Već postoji: za svaki ekran, izvorna pozadina i providni sloj pripremaju se pri pokretanju i ponovo grade kada se ekran promeni. Pri okidanju ništa se ne stvara: slika se zamrzava i zatamnjuje za 57 ms pod Windows-om, na dva 4K ekrana.',
        puces: [
          'Merenja i metoda objavljeni u repozitorijumu',
          'Desni klik otkazuje i sve oslobađa',
          'Predviđeno: međuspremnik za manje od 50 ms',
        ],
        legende: '',
      },
      {
        titre: 'Selekcija do piksela',
        texte:
          'Predviđeno za prvu verziju: na zamrznutom ekranu oblast se crta, pomera i podešava do piksela sa tastature, uz pomoć lupe, dimenzija uživo i privlačenja uz prozore. Geometrija za više ekrana već je spremna.',
        puces: [
          'Pipeta: boja u HEX, RGB ili HSL',
          'Režim prozora: prelazak mišem, pa klik',
          'Selekcija koja se proteže preko više ekrana',
        ],
        legende: '',
      },
      {
        titre: 'Anotacije bez oštećenja',
        texte:
          'Predviđeni uređivač čuva originalnu sliku netaknutom i anotacije beleži odvojeno: snimak ćete moći da otvorite i danima kasnije, da pomerite strelicu ili ispravite tekst, pre izvoza konačne slike.',
        puces: [
          'Numerisani koraci, automatski prenumerisani',
          'Zamućivanje i pikselizacija trajni pri izvozu',
          'Izvoz u fajl ili u međuspremnik',
        ],
        legende: '',
      },
      {
        titre: 'Uredno složeni snimci',
        texte:
          'U prvoj verziji svaki snimak biće pravi fajl, nazvan po vašem šablonu, uz aplikaciju, naslov prozora i datum. Lokalni indeks, koji se uvek može ponovo izgraditi, pronaći će ga posle nekoliko otkucanih slova.',
        puces: [
          'Šablon imena: datum, aplikacija, naslov, brojač',
          'Metapodaci upisani i u sam PNG fajl',
          'Pretraga celog teksta, sortiranje i filteri',
        ],
        legende: '',
      },
      {
        titre: 'Uvek nadohvat ruke',
        texte:
          'Snapitachi je zamišljen da čeka u sistemskoj traci, bez otvorenog prozora: globalna prečica za svaki režim, odloženo snimanje sa odbrojavanjem i komandna linija za skripte.',
        puces: [
          'Zatvaranje prozora ga samo skriva',
          'Pokretanje sa sistemom, odmah skriven',
          'Wayland: osnovni režim preko portala',
        ],
        legende: '',
      },
    ],
  },
  galerisu: {
    traduction: 'veverica',
    embleme: 'Veverica koja skuplja i čuva svoje blago, sa fotografijom u šapama.',
    categorie: 'Upravljanje fotografijama',
    accroche: 'Lokalni menadžer fotografija: vaša fototeka sređena, pronađena, zaštićena.',
    description:
      'Galerisu uvozi, razvrstava i pronalazi vaše fotografije, otkriva duplikate i šifruje privatne slike. Njegova PostgreSQL baza je ugrađena: ništa ne treba instalirati, a prenosiva verzija staje na USB fleš.',
    points: [
      {
        titre: 'Prikaz u kolonama',
        texte:
          'Jedan klik prikazuje fotografiju ili stavku desno, sa ocenom i vezama; dvostruki klik je otvara.',
      },
      {
        titre: 'Duplikati i slične slike',
        texte:
          'Tačne kopije i vizuelno slične slike pronađene, pa spojene bez gubitka osoba, albuma i tagova.',
      },
      {
        titre: 'Automatska pravila',
        texte:
          'Albumi, osobe, tagovi ili ocene dodeljeni prema imenu fajla, uz pregled pre primene.',
      },
      {
        titre: 'Osobe, albumi, mesta',
        texte:
          'Nadimci i portreti, albumi, obojeni tagovi, sajtovi i geografske pozicije, ocene i omiljene.',
      },
      {
        titre: 'Svakodnevna diskrecija',
        texte:
          'Privatne slike šifrovane na disku, posebna galerija i režim privatnosti koji sve skriva jednim klikom.',
      },
      {
        titre: 'Ništa za instaliranje',
        texte:
          'Ugrađeni PostgreSQL, prenosiva verzija: podešavanja, slike i baza u jednoj fascikli.',
      },
    ],
    legendes: [],
    presentation: [
      'Galerisu je za one čije se fotografije gomilaju u beskrajnim fasciklama: porodične uspomene, arhive, slike skupljane godinama. Okuplja ih u jednu fototeku, razvrstava po osobama, albumima i tagovima, i pomaže vam da pronađete onu koju tražite bez preturanja po disku.',
      'Razvrstavanje ide gotovo samo od sebe: pravila čitaju imena fajlova već pri uvozu, duplikati se otkrivaju, a kopije spajaju bez gubitka veza. Za pregledanje, prikaz u kolonama pokazuje svaku fotografiju ili album pored liste, bez napuštanja stranice (uskoro). A privatne slike nestaju sa ekrana jednim klikom.',
      'Sve ostaje kod vas: PostgreSQL baza dolazi sa aplikacijom i pokreće se zajedno s njom, a prenosiva verzija nosi slike, bazu i podešavanja u jednoj fascikli. Teme celog paketa i režim visokog kontrasta su uključeni. Opcione AI funkcije ostaju isključene dok ih ne uključite, a može ih pokretati i lokalni model.',
    ],
    fonctions: [
      {
        titre: 'Uvoz bez čekanja',
        texte:
          'Prevucite slike ili izaberite fasciklu: Galerisu je prolazi celu, zajedno sa podfasciklama, u pozadini, i pušta vas da u međuvremenu radite. Svaka fotografija dobija WebP sličicu i odmah prolazi kroz vaša automatska pravila.',
        puces: [
          'Napredak se prati, uvoz se uvek može otkazati',
          'Fajlovi koji već postoje preskaču se pri uvozu',
          'JPEG, PNG, GIF, WebP, BMP i TIFF',
        ],
        legende: '',
      },
      {
        titre: 'Pronađite svaku fotografiju',
        texte:
          'Galerija se filtrira po osobi, albumu, tagu, sajtu, poziciji ili oceni i glatko se pomera čak i u ogromnoj fototeci. U prikazu u kolonama album ili osoba prikazuje svoje fotografije, a ona koju izaberete otvara se u četvrtoj koloni (uskoro).',
        puces: [
          'Ocena i omiljeno menjaju se u panelu (uskoro)',
          'Kolone promenljive širine, prikaz se može isključiti (uskoro)',
          'Višestruki izbor: tagovi, albumi, osobe odjednom',
        ],
        legende: '',
      },
      {
        titre: 'Duplikati razotkriveni',
        texte:
          'Galerisu pronalazi tačne kopije, a zatim grupiše vizuelno slične slike pomoću perceptivnog otiska. Pri spajanju birate verziju koju čuvate: ona preuzima osobe, albume, tagove, sajtove i pozicije obrisanih kopija.',
        puces: [
          'Prag sličnosti podešava se klizačem',
          'Lažni pogoci ostaju ignorisani i kasnije',
          'Označeni su i duplikati osoba',
        ],
        legende: '',
      },
      {
        titre: 'Pravila koja razvrstavaju',
        texte:
          'Pravilo povezuje obrazac imena fajla sa radnjama: album, osoba, tag, sajt, pozicija, ocena, omiljeno ili privatna slika. Primenjuje se pri svakom uvozu, ili jednim klikom na postojeće fotografije, posle pregleda onoga što će se promeniti.',
        puces: [
          'Sadrži, počinje sa, završava se sa ili regularni izraz',
          'Prikaz Fajlovi: pravila koja ciljaju svaki fajl',
          'Opcioni AI: jedna rečenica, nacrt pravila',
        ],
        legende: '',
      },
      {
        titre: 'Privatne slike, daleko od pogleda',
        texte:
          'Slika označena kao privatna šifruje se na disku, i original i sličica, vašim ključem za šifrovanje. Privatne slike ostaju skrivene dok ih ne otključate: svakodnevna diskrecija, a ne sef.',
        puces: [
          'Privatna galerija, odvojena od ostalih',
          'Jedan klik ponovo sve skriva',
          'Nikada se ne šalju AI funkcijama',
        ],
        legende: '',
      },
    ],
  },
  kodama: {
    traduction: 'duh drveća',
    embleme: 'Izdanak sa dva lista iz kog se šire talasi eha.',
    categorie: 'API klijent',
    accroche:
      'Pozovi. Eho odgovara. Lokalni API klijent: alternativa za Postman, Insomnia i Bruno.',
    description:
      'Kodama šalje vaše REST i GraphQL zahteve i proverava odgovore, bez naloga, bez sinhronizacije u oblaku i bez telemetrije. Razvoj prve verzije je u toku.',
    points: [
      {
        titre: 'Bez naloga i oblaka',
        texte:
          'Sve ostaje na vašem računaru: bez registracije, bez sinhronizacije, bez telemetrije.',
      },
      {
        titre: 'Kolekcije u fajlovima',
        texte:
          'Jedan čitljiv YAML fajl po zahtevu, spreman za Git; tajne ostaju u sistemskom privesku ključeva.',
      },
      {
        titre: 'REST i GraphQL',
        texte:
          'Promenljive sa opsezima, okruženja, autentifikacija sve do OAuth2 sa PKCE; JavaScript skripte i GraphQL introspekcija planirani su za 0.3.',
      },
      {
        titre: 'Glatko i uz ogromne odgovore',
        texte:
          'Crtaju se samo vidljivi redovi: odgovor od nekoliko megabajta ostaje gladak, uz JSONPath filter i pretragu.',
      },
      {
        titre: 'Kampanje i Staze',
        texte:
          'Kolekcije ponovljene nad CSV ili JSON skupom podataka i nizovi zahteva nacrtani kao dijagram, debagovani korak po korak.',
      },
      {
        titre: 'Iz komandne linije',
        texte:
          'Komanda kodama za kontinuiranu integraciju: iste kolekcije, kampanje i Staze, izlazni kodovi, JUnit i HTML izveštaji.',
      },
    ],
    legendes: [],
    presentation: [
      'Kodama je namenjena programerima i testerima koji ceo dan pozivaju API-je i žele da njihovi zahtevi ostanu kod njih. Nema naloga, nema timskog prostora u oblaku: kolekcija je obična fascikla, a svaki zahtev mali YAML fajl koji Git čuva u verzijama i koji se lako čita u pregledu koda.',
      'U svakodnevnom radu sastavite zahtev, pošaljete ga i eho se odmah vraća: list obojen prema statusu, trajanje i telo koje ostaje čitljivo čak i kada je ogromno. Zatim idete dalje: provere bez koda, kampanje ponovljene nad skupom podataka, Staze nacrtane kao dijagram i ista kolekcija u kontinuiranoj integraciji.',
      'Kodama je još u razvoju: osnova verzije 0.1 je završena, Staze su tu, a OAuth2, proksi, sertifikati i kolačići su upravo stigli. Opcioni AI pomoćnici, isključeni po podrazumevanoj vrednosti, objašnjavaju grešku ili predlažu provere, a da nikada ne vide vrednost tajne promenljive. JavaScript skripte i GraphQL introspekcija planirani su za 0.3.',
    ],
    fonctions: [
      {
        titre: 'Staze sa tačkama prekida',
        texte:
          'Staza povezuje zahteve: korak preuzima token koji je primio prethodni, bira granu ili prolazi kroz listu. Sastavlja se kao dijagram, a zatim pregleda korak po korak, uključujući tačke prekida.',
        puces: [
          'Uslovi, petlje, pauze, dnevnik i podstaze',
          'Stek i promenljive uživo tokom pauze',
          'Čitljiv .trail.yml fajl, pokreće se i iz CLI-ja',
        ],
        legende:
          'Staza „Inscription d’un administrateur” posle izvršavanja: devet uspešnih koraka i pregled koraka detail.',
      },
      {
        titre: 'Sačuvane i upoređene kampanje',
        texte:
          'Ponovo pokrenite fascikle ili zahteve, jednom za svaki red CSV ili JSON fajla. Kampanja se čuva uz kolekciju, a svako pokretanje se poredi sa prethodnim: novi neuspesi, zahtevi koji usporavaju.',
        puces: [
          'Fajl .campaign.yml u verzijama uz kolekciju',
          'Samostalni HTML i JUnit izveštaji',
          'Ista kampanja na komandnoj liniji',
        ],
        legende:
          'Dva pokretanja kampanje „Recette des utilisateurs” upoređena: uspesi, neuspesi, trajanje i nestala slanja.',
      },
      {
        titre: 'Testovi bez pisanja koda',
        texte:
          'Svaki zahtev nosi svoje provere: status, trajanje, zaglavlje, JSONPath polje ili JSON šemu. Proveravaju se pri svakom slanju, a vrednosti preuzete iz odgovora koriste sledeći zahtevi, kao token za prijavu.',
        puces: [
          'Jednako, sadrži, regularni izraz, dužina, tip…',
          'JSON šema: svako odstupanje sa svojom putanjom',
          'Token preuzet iz odgovora, ostaje sakriven',
        ],
        legende:
          '„Créer un utilisateur”: tri uspešne provere, uključujući JSON šemu, i identifikator preuzet iz odgovora.',
      },
      {
        titre: 'OAuth2, proksi i kolačići',
        texte:
          'Kodama sama pribavlja OAuth2 tokene, preko autorizacionog koda sa PKCE ili client credentials, čuva ih u privesku ključeva i osvežava ih pre isteka. Proksi, korporativni sertifikacioni autoriteti i klijentski sertifikati podešavaju se jednom za računar.',
        puces: [
          'Sistemski, ručni ili SOCKS5 proksi, sa izuzecima',
          'Klijentski sertifikati PEM ili PKCS#12 (mTLS)',
          'Tegla kolačića po okruženju, sa izmenama',
        ],
        legende:
          '„Lister les utilisateurs” sa OAuth2 i PKCE: važeći token, automatski osvežavan, i zahtev kako je poslat, sa sakrivenim tokenom i kolačićem.',
      },
      {
        titre: 'Uvoz, izvoz i dokumentacija',
        texte:
          'Postman, Insomnia ili Bruno kolekcija (uključujući OAuth2), OpenAPI definicija ili HAR snimak postaju Kodama fajlovi, uz izveštaj o onome što još treba uraditi. Nijedna tajna se ne upisuje kao običan tekst.',
        puces: [
          'Izvoz u OpenAPI i samostalna HTML dokumentacija',
          'Primeri koda: cURL, C#, Python, Go…',
          'Kolekcija ažurirana iz svoje OpenAPI definicije',
        ],
        legende:
          'Izveštaj o uvozu Postman kolekcije: tajne za unos, među njima i tajna OAuth2 klijenta, i skripte sačuvane za 0.3.',
      },
    ],
  },
  kagiryu: {
    traduction: 'zmaj',
    embleme: 'Mali zmaj (ryū) boje žada koji u šapama drži ključ (kagi).',
    categorie: 'Menadžer lozinki',
    accroche: 'Vaše tajne pod zmajevom stražom. Lokalni menadžer lozinki, bez naloga i bez oblaka.',
    description:
      'Kagiryu čuva lozinke, tajne i zaštićene beleške u šifrovanom sefu koji ostaje na vašem računaru: bez naloga, bez sinhronizacije u oblaku i bez telemetrije. Razvoj prve verzije je u toku.',
    points: [
      {
        titre: 'Bez naloga i oblaka',
        texte:
          'Jedan fajl sefa na vašem računaru: bez registracije, bez sinhronizacije, bez telemetrije.',
      },
      {
        titre: 'Autentifikovano šifrovanje',
        texte:
          'Ključ izveden iz glavne lozinke pomoću Argon2id, sef šifrovan i autentifikovan pomoću XChaCha20-Poly1305.',
      },
      {
        titre: 'Automatsko zaključavanje',
        texte:
          'Sef se zaključava posle perioda neaktivnosti, kada se ekran zaključa i pri prelasku u stanje spavanja.',
      },
      {
        titre: 'Sedam vrsta stavki',
        texte:
          'Prijave, zaštićene beleške, kartice, identiteti, SSH ključevi, API pristupni podaci i licence; prilagođena polja, fascikle, oznake, omiljene stavke i korpa.',
      },
      {
        titre: 'Generator',
        texte:
          'Lozinke i pristupne fraze generisane na zahtev; kopija se sama briše iz međuspremnika.',
      },
      {
        titre: 'Pristupačnost',
        texte:
          'Teme visokog kontrasta, jasno vidljiv fokus, smanjeno kretanje i podesiva veličina teksta; na francuskom, engleskom i srpskom.',
      },
    ],
    legendes: [],
    presentation: [
      'Kagiryu je namenjen onima koji žele da lozinke čuvaju kod sebe, bez pretplate i bez servera kojem moraju da veruju. Sef je običan fajl, šifrovan i autentifikovan: glavna lozinka nikada ne napušta vaš računar, a bez nje fajl ostaje nečitljiv.',
      'U svakodnevnom radu sve ide preko tastature: trenutna pretraga, paleta komandi i tri okna koja se mogu proširiti ili skupiti. Lozinku ili jednokratni kod kopirate jednim potezom, a međuspremnik se ubrzo sam očisti.',
      'Kagiryu je još u razvoju: verzija 0.2 objediniće sve što je potrebno za svakodnevnu upotrebu. Tajne ostaju u Rust jezgru, a interfejs dobija vrednost samo kada je otkrijete. Biometrija, provera zdravlja lozinki, prilozi, passkey ključevi, proširenje za pregledač i sinhronizacija dolaze kasnije.',
    ],
    fonctions: [
      {
        titre: 'Sve sa tastature',
        texte:
          'Pretraga reaguje od prvog slova, a paleta komandi pokreće bilo koju radnju bez napuštanja tastature. Fascikle i oznake u jednom oknu, lista u drugom, stavka u trećem: svako okno se može proširiti ili skupiti.',
        puces: ['Trenutna pretraga', 'Paleta komandi', 'Potpuna navigacija tastaturom'],
        legende: '',
      },
      {
        titre: 'Ugrađeni jednokratni kodovi',
        texte:
          'Dodajte TOTP kod stavci preko njene otpauth:// adrese ili slike njenog QR koda: Kagiryu prikazuje kod i preostalo vreme i kopira ga jednim potezom.',
        puces: [
          'Adresa otpauth:// ili slika QR koda',
          'Odbrojavanje do sledećeg koda',
          'Kopija se automatski briše iz međuspremnika',
        ],
        legende: '',
      },
      {
        titre: 'Međuspremnik pod kontrolom',
        texte:
          'Kopiranje se obavlja u Rust jezgru: tajna ne prolazi kroz interfejs, a međuspremnik se briše posle zadatog vremena. Lozinka se prikazuje samo kada to zatražite.',
        puces: [
          'Automatsko brisanje međuspremnika',
          'Tajna se prikazuje samo na zahtev',
          'Generator lozinki i pristupnih fraza',
        ],
        legende: '',
      },
      {
        titre: 'Prelazak sa drugog menadžera',
        texte:
          'Uvezite JSON izvoz iz Bitwardena ili CSV fajl iz pregledača i nastavite sa svojim stavkama. Za rezervnu kopiju ili prelazak na drugi računar, šifrovani izvoz nosi ceo sef.',
        puces: [
          'Bitwarden (JSON), pregledači i opšti CSV',
          'Šifrovani izvoz, spreman za ponovni uvoz',
          'Izvoz u čistom tekstu, uz upozorenje',
        ],
        legende: '',
      },
      {
        titre: 'Rezervne kopije i rotacija ključeva',
        texte:
          'Kagiryu čuva šifrovane rezervne kopije vašeg sefa i ume da obnovi svoje ključeve za šifrovanje. Manifest sefa je autentifikovan: svaka izmena fajla se otkriva.',
        puces: [
          'Šifrovane rezervne kopije kojima upravlja aplikacija',
          'Rotacija ključeva sefa',
          'Autentifikovan manifest',
        ],
        legende: '',
      },
    ],
  },
  inkoi: {
    traduction: 'šaran',
    embleme:
      'Šaran kōhaku (koi) uvijen u ensō, krug povučen jednim potezom četkice, oko kapi mastila (ink).',
    categorie: 'Beleške i dokumenti',
    accroche: 'Beleške, dokumenti, sveske i projekti na jednom mestu. Lokalno, bez pretplate.',
    description:
      'Inkoi okuplja dokumente od blokova, rukom pisane sveske za olovku, baze podataka, tabelu, dijagrame i kontrolne table. Vaše stranice ostaju na vašem uređaju, u SQLite bazi. Razvoj prve verzije je u toku.',
    points: [
      {
        titre: 'Dokumenti od blokova',
        texte:
          'Meni „/”, naslovi i blokovi koji se sklapaju, okviri, kolone, tabele, jednačine, kod, veze između stranica i povratne veze.',
      },
      {
        titre: 'Sveske za olovku',
        texte:
          'Mastilo osetljivo na pritisak, razni papiri, laso, gumica po potezu ili po oblasti, prepoznavanje oblika i odbacivanje dlana.',
      },
      {
        titre: 'Baze podataka',
        texte:
          'Tipizovana svojstva, formule, relacije i zbirovi; prikazi tabela, kanban, kalendar, hronologija, galerija, lista i obrazac.',
      },
      {
        titre: 'Lokalno pre svega',
        texte:
          'Vaše stranice ostaju u SQLite bazi na uređaju, uz rezervnu kopiju pre svake promene formata i čitljivu ZIP arhivu svih vaših podataka.',
      },
      {
        titre: 'Šifrovana sinhronizacija',
        texte:
          'Šifrovana s kraja na kraj, preko fascikle koju već sinhronizujete (OneDrive, Google Drive, NAS, Syncthing…): bez servera i bez naloga.',
      },
      {
        titre: 'AI po vašoj meri',
        texte:
          'Isključen podrazumevano, s vašim ključem (Claude, OpenAI, Gemini), vašom pretplatom na GitHub Copilot ili lokalnim modelom; šalje se samo sadržaj koji izaberete.',
      },
    ],
    legendes: [
      'Početna: pozdrav, stranica dana, današnji zadaci i nedavne stranice.',
      'Projekat kao kanban: kolone, oznake i grupe koje se sklapaju.',
      'Mapa uma, napravljena tastaturom.',
    ],
    presentation: [
      'Inkoi u jednoj aplikaciji okuplja ono što obično traži nekoliko njih: stranice i dokumente od blokova, sveske pisane olovkom, baze podataka, tabelu s formulama, zadatke s podsetnicima i dijagrame.',
      'Sve ostaje na vašem uređaju. Stranice žive u SQLite bazi, a sinhronizacija ide preko fascikle koju već sinhronizujete, šifrovana s kraja na kraj, bez servera kome treba verovati. AI je podrazumevano isključen i dobija samo ono što mu poverite.',
      'Inkoi je još u razvoju, pre prve objavljene verzije. Do novembra 2026. zvao se Notylus.',
    ],
    fonctions: [
      {
        titre: 'Pisanje knjige',
        texte:
          'Knjiga okuplja svoje delove u stablu stranica: korice, naslovnu stranu, poglavlja, indeks. Plan se može preurediti, svaki deo broji svoje reči, a ciljevi pisanja prate knjigu i dan.',
        puces: [
          'Plan koji se preuređuje, filter i višestruki izbor',
          'Brojač reči i ciljevi pisanja',
          'Režim čitanja cele knjige',
        ],
        legende: 'Plan knjige, s brojem reči svakog dela i ciljem pisanja.',
      },
      {
        titre: 'Kontrolne table',
        texte:
          'Vidžeti na mreži od 12 kolona, pomeraju se i menjaju veličinu mišem, prstom ili tastaturom: pokazatelji, grafikoni, liste i beleške, koje jezgro računa iz baza prostora.',
        puces: [
          'Mreža od 12 kolona, upotrebljiva tastaturom',
          'Pokazatelji, grafikoni, liste i beleške',
          'Redovi svake baze čitaju se samo jednom',
        ],
        legende: 'Prodajna kontrolna tabla: pokazatelji i grafikoni iz baze.',
      },
      {
        titre: 'Hronologija projekta',
        texte:
          'Prikaz hronologije baze, u stilu Ganta: trake koje se prevlače i razvlače, prekretnice, napredak, grupisanje po fazama i strelice zavisnosti koje pomeraju naredne zadatke.',
        puces: [
          'Trake koje se prevlače i razvlače',
          'Prekretnice i napredak',
          'Zavisnosti koje pomeraju naredne zadatke',
        ],
        legende: 'Plan lansiranja, grupisan po fazama.',
      },
      {
        titre: 'Dijagrami',
        texte:
          'Organigrami i dijagrami toka u stilu Visia ili draw.io, s bibliotekom od 148 oblika u 10 kategorija: opšte, strelice, dijagram toka, BPMN, UML, entiteti i veze, mreža, makete…',
        puces: ['Biblioteka od 148 oblika', 'Mape uma i table za crtanje', 'Izvoz u sliku'],
        legende: 'Arhitektura aplikacije nacrtana bibliotekom oblika.',
      },
      {
        titre: 'Knjiga recepata',
        texte:
          'Šablon spreman za upotrebu: svaki recept ima sastojke i korake, galerija se filtrira, spisak za kupovinu se sam sastavlja, a režim „u kuhinji” čuva ekran čitljivim dok kuvate.',
        puces: ['Galerija recepata, filteri i prikazi', 'Spisak za kupovinu', 'Režim „u kuhinji”'],
        legende: 'Knjiga recepata kao galerija.',
      },
    ],
  },
  baku: {
    traduction: 'proždirač košmara',
    embleme: 'Okrugli, pospani baku s kratkom surlom, pod mladim mesecom.',
    categorie: 'Razvojno okruženje',
    accroche:
      'Jokai koji proždire košmare. Ovde proždire bagove: besplatan, lokalni IDE za .NET i veb.',
    description:
      'Baku je brzo razvojno okruženje za C#, ASP.NET, Angular, React i TypeScript, bez pretplate, bez naloga, bez telemetrije. Razvoj prve verzije je u toku.',
    points: [
      {
        titre: 'Besplatno i lokalno',
        texte:
          'Bez pretplate, bez naloga, bez telemetrije: radni prostori, podešavanja i raspored panela ostaju na vašem računaru.',
      },
      {
        titre: 'Potpun C# i TypeScript',
        texte:
          'Roslyn jezički server za C#, TypeScript server za veb i Angular: dopunjavanje, opisi, dijagnostika, akcije nad kodom i preimenovanje.',
      },
      {
        titre: 'Debagovanje .NET-a i veba',
        texte:
          '.NET aplikacije sa netcoredbg, Node.js i pregledač sa vscode-js-debug, dva slobodna debagera; složene sesije i povezivanje s procesom.',
      },
      {
        titre: 'Testovi i pokrivenost',
        texte:
          'xUnit, NUnit i MSTest, Vitest, Jest, Karma i Playwright u jednom panelu, pokrenuti ili debagovani, s pokrivenošću linija i grana.',
      },
      {
        titre: 'Git, bez ostatka',
        texte:
          'Stanje fajlova, blame, istorija fajla i aktivna grana; komitovi, spajanja i udaljeni repozitorijumi ostaju u Gitsune-u, na jedan klik.',
      },
      {
        titre: 'Opciona veštačka inteligencija',
        texte:
          'Asistent koji razgovara o vašem kodu sa dobavljačem po vašem izboru, podrazumevano isključen: ništa se ne šalje dok ga ne uključite.',
      },
    ],
    legendes: [
      'Angular komponenta otvorena u editoru, pored rešenja Contoso.Shop u pregledaču.',
      'Roslyn dopunjavanje za C# u ASP.NET Core kontroleru, s dokumentacijom izabrane metode.',
      'NuGet menadžer rešenja: paket, njegove verzije i projekti koji ga koriste.',
    ],
    presentation: [
      'Baku je namenjen .NET i veb programerima koji žele potpuno okruženje bez pretplate i naloga: Visual Studio rešenje, Angular projekat ili običan folder otvara se u svojoj kartici, s pregledačem rešenja, zavisnostima koje čita MSBuild, NuGet-om, terminalom i zadacima.',
      'Svakodnevno pišete uz pomoć jezičkih servera za C# i TypeScript, gradite, pokrećete početni projekat s njegovim skupovima argumenata, debagujete i ponovo pokrećete neuspele testove. Teži alati, profajler, Entity Framework ili pokrivenost, učitavaju se samo na zahtev, pa pokretanje ostaje brzo.',
      'Baku je još u razvoju: još nema objavljenu verziju. Deo je paketa Bestiaire: Git je prepušten Gitsune-u, a konektori za Jiru, Confluence i GitHub dele se s ostalim aplikacijama.',
    ],
    fonctions: [
      {
        titre: 'Debagovanje korak po korak',
        texte:
          'Pokrenite početni projekat pod debagerom ili se povežite s pokrenutim procesom. Tačke prekida, promenljive, stek poziva i izlaz aplikacije ostaju pred očima, a konfiguracije pokretanja dele se s timom.',
        puces: [
          'Uslovne tačke prekida i tačke beleženja',
          'Podešavanja izuzetaka i „Samo moj kod”',
          'Fajl .baku/launch.json koji se komituje s kodom',
        ],
        legende:
          'Sesija zaustavljena u OrdersController-u: lokalne promenljive, stek poziva i izlaz API-ja.',
      },
      {
        titre: 'Svi testovi u jednom panelu',
        texte:
          'Testovi radnog prostora kao stablo, od projekta do slučajeva parametrizovanog testa, sa stanjem i trajanjem. Pokrenite ili debagujte test, grupu ili ceo projekat; neuspeh prikazuje poruku, upoređene vrednosti i stek.',
        puces: [
          'xUnit, NUnit, MSTest, Vitest, Jest, Karma, Playwright',
          'Teorije, TestCase i DataRow detaljno',
          'Pokretanje i debagovanje iz editora',
        ],
        legende:
          'Panel Testovi: Total_sums_the_lines ne prolazi, s očekivanom vrednošću, dobijenom vrednošću i stekom.',
      },
      {
        titre: 'Pokrivenost koda',
        texte:
          'Pokrenite testove s pokrivenošću: svaki fajl prikazuje pokrivene linije i grane, a editor ih boji. Baku koristi kolektor koji projekat već ima i nikad mu ne dodaje paket.',
        puces: [
          'Linije i grane, po projektu i po fajlu',
          'Pokrivenost linija izmenjenih na grani',
          'Boje na margini editora',
        ],
        legende:
          'Panel Pokrivenost posle testova Contoso.Shop: pokrivene linije i grane, fajl po fajl.',
      },
      {
        titre: 'Entity Framework',
        texte:
          'Panel Entity Framework navodi DbContext klase, njihove entitete i migracije, za EF Core 6 i novije kao i za EF6. Model se crta kao dijagram, a generisanje iz baze drži niz za povezivanje van komandne linije.',
        puces: [
          'Dijagram entiteta, sačuvani položaji',
          'Migracije dodate, primenjene ili uklonjene',
          'Uključujući .edmx fajlove',
        ],
        legende: 'Dijagram ShopDbContext-a: entiteti, svojstva i veze.',
      },
      {
        titre: '.NET profajler',
        texte:
          'Izaberite pokrenutu .NET aplikaciju: profajler beleži gde odlazi njeno procesorsko vreme, prati memoriju i prikazuje svaki HTTP zahtev s njegovim SQL komandama i odlaznim pozivima, bez izmene aplikacije.',
        puces: [
          'Plameni graf, stablo poziva i vruće tačke',
          'ASP.NET Core zahtevi uživo, uključujući SQL',
          'Analiza profila veštačkom inteligencijom, na zahtev',
        ],
        legende:
          'Procesorski profajler na API-ju Contoso.Shop: plameni graf snimka od tri sekunde.',
      },
    ],
  },
};
