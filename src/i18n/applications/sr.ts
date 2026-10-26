import type { TextesApplications } from '../../data/applications';

/** Tekstovi aplikacija na srpskom (latinica). */
export const applicationsSr: TextesApplications = {
  gitsune: {
    traduction: 'lisica',
    embleme: 'Kitsune-men, maska lisice sa japanskih festivala.',
    categorie: 'Git klijent',
    accroche: 'Elegantan i brz Git klijent: vizuelna jasnoća GitKrakena, efikasnost Forka.',
    description:
      'Gitsune objedinjuje istoriju, indeksiranje, konflikte, pull requestove i issue-e u brzom interfejsu, čak i na repozitorijumu od 50.000 komitova. Git je ugrađen: ništa drugo ne treba instalirati.',
    points: [
      {
        titre: 'Graf komitova',
        texte:
          'Obojen po granama, sa avatarima, tagovima i stashevima; virtualizovan da ostane gladak i na desetinama hiljada komitova.',
      },
      {
        titre: 'Indeksiranje po blokovima',
        texte:
          'Fajl po fajl ili blok po blok, diff u liniji ili uporedo, pomoćnik za rešavanje konflikata u tri panela.',
      },
      {
        titre: 'Pull requestovi i issue-i',
        texte:
          'GitHub, Azure DevOps, GitLab i Bitbucket: pregledi, CI provere, table sa prevlačenjem.',
      },
      {
        titre: 'Više naloga i SSH',
        texte:
          'Jedan nalog po repozitorijumu, tokeni u sistemskom privesku ključeva, generisanje ed25519 ključeva.',
      },
      {
        titre: 'Potpisani i konvencionalni komitovi',
        texte:
          'Potpisivanje OpenPGP, SSH ili X.509; pomoć pri pisanju Conventional Commits poruka, zaštićene grane.',
      },
      {
        titre: 'AI asistenti',
        texte:
          'Uputstva, skillovi i agenti za Claude, Copilot, Codex ili Cursor, uređeni i podeljeni sa timom.',
      },
    ],
    legendes: ['Graf komitova i detalji komita', 'Pull requestovi, uključujući nizove PR-ova'],
  },
  datanuki: {
    traduction: 'rakunopas',
    embleme: 'Tanuki sa listom kojim se, u pričama, preobražava.',
    categorie: 'Klijent za baze podataka',
    accroche: 'Brz i elegantan klijent za baze podataka, naslednik SQL Developera.',
    description:
      'Sedam mehanizama iza jednog interfejsa: SQL radni listovi, planovi izvršavanja, dizajn tabela, dijagrami i Entity Framework modeli. Lozinke ostaju u sistemskom privesku ključeva.',
    points: [
      {
        titre: 'Sedam baza, jedan interfejs',
        texte:
          'SQL Server, PostgreSQL, Oracle, MySQL, MariaDB, SQLite i DuckDB, uz mehanizam napisan u Rustu.',
      },
      {
        titre: 'SQL radni listovi',
        texte:
          'Dovršavanje prema klauzuli, izvršavanje naredbe pod kursorom, SQL*Plus komande, .sql fajlovi u svom kodiranju.',
      },
      {
        titre: 'Planovi izvršavanja',
        texte: 'Normalizovani i analizirani za svaku bazu: skupe operacije se odmah uočavaju.',
      },
      {
        titre: 'Vizuelni dizajn',
        texte:
          'Tabele, indeksi, strani ključevi, ograničenja i pogledi; skripta se pravi na dijalektu baze.',
      },
      {
        titre: 'Dijagrami',
        texte: 'Veze iscrtane mišem, poravnavanje, izvoz u PNG, SVG ili skriptu za kreiranje.',
      },
      {
        titre: 'Entity Framework',
        texte: 'EDMX modeli (EF 6) ažurirani bez gubitka vaših preimenovanja, i EF Core kod.',
      },
    ],
    legendes: [
      'Početna strana i konekcije',
      'Dijagram tabela i njihovih veza',
      'Plan izvršavanja SQL Server upita',
    ],
  },
  loginu: {
    traduction: 'pas',
    embleme: 'Šiba detektiv koji prati trag ispod svog kariranog šešira.',
    categorie: 'Pregledač logova',
    accroche: 'Pregledač logova koji prati trag: brz, u realnom vremenu i sa više izvora.',
    description:
      'Loginu čita vaše fajlove na mestu, čak i od više gigabajta, prepoznaje njihov format i prikazuje nove redove uživo. Više izvora se spaja na jednu vremensku liniju.',
    points: [
      {
        titre: 'Zaista brz',
        texte: 'Oko 150 MB/s pri učitavanju, pretraga kroz 3 miliona redova za 0,2 s.',
      },
      {
        titre: 'U realnom vremenu',
        texte:
          'Ponovo se čitaju samo dodati bajtovi; rotacija i skraćivanje fajlova se prepoznaju, fascikle se prate.',
      },
      {
        titre: 'Prikazi sa više izvora',
        texte:
          'Fajlovi spojeni i sortirani po vremenu, filter ±5 s oko događaja, korelacija po identifikatoru.',
      },
      {
        titre: 'Prepoznati formati',
        texte:
          'log4j, Serilog, NLog, JSON, journald, IIS, Kubernetes, syslog, ERRORLOG SQL Servera…',
      },
      {
        titre: 'Filteri i formatiranje',
        texte: 'Filteri po koloni, kolone izdvojene regexom, uslovno formatiranje, obeleživači.',
      },
      {
        titre: 'Profili i tragovi',
        texte: 'Flame graph CPU profila, HAR mrežni tragovi i SQL planovi u istom prozoru.',
      },
    ],
    legendes: [
      'Dva izvora spojena na jednu vremensku liniju',
      'Detalji događaja i njegova korelacija',
    ],
  },
  makeneko: {
    traduction: 'mačka',
    embleme: 'Maneki-neko, mačka koja donosi sreću, sa zlatnim zvoncem.',
    categorie: 'Automatizacija buildova',
    accroche: 'Automatizacija buildova u duhu Visual Build Pro-a, sa komandnom linijom za CI.',
    description:
      'Makeneko opisuje build kao stablo koraka, ili dijagram, sa makroima, uslovima i granama. Isti projekat radi u aplikaciji i u Jenkinsu, Bamboou ili Azure DevOps-u.',
    points: [
      {
        titre: 'Stablo ili dijagram',
        texte:
          'Uslovi, grane „Onda” i „Inače”, podrutine, petlje i koraci čišćenja koji se uvek izvršavaju.',
      },
      {
        titre: 'Paralelno',
        texte: 'Testovi, CodeQL i SonarQube uporedo, ili u pozadini do koraka „Čekaj”.',
      },
      {
        titre: 'Akcije za ceo ciklus',
        texte:
          'MSBuild, Visual Studio, .NET testovi, Git, SVN, NuGet, npm, Docker, SQL Server, potpisivanje koda…',
      },
      {
        titre: 'Raspoređivanje',
        texte: 'PsExec, WinRM, SSH, Web Deploy, Windows servisi, Robocopy, FTP i SFTP.',
      },
      {
        titre: 'Zaštićene tajne',
        texte:
          'Šifrovani trezor, Keeper, 1Password, Azure Key Vault ili AWS; nijedna tajna vrednost u logu.',
      },
      {
        titre: 'Kontinuirana integracija',
        texte:
          'Komandna linija, uvoz Visual Build Pro projekata i migracija u nativne pipeline-ove.',
      },
    ],
    legendes: [
      'Stablo koraka i build u toku',
      'Isti build kao dijagram',
      'Koraci koji se izvršavaju paralelno',
    ],
  },
  snapitachi: {
    traduction: 'lasica',
    embleme: 'Itachi koji iskače iz selekcije u toku, šapama oslonjen na okvir.',
    categorie: 'Snimanje ekrana',
    accroche: 'Napredno snimanje ekrana, brzo i elegantno: laka alternativa SnagIt-u.',
    description:
      'Snapitachi teži trenutnom snimanju, potpunom uređivaču anotacija i biblioteci sa pretragom, bez ikakvog slanja u oblak. Razvoj prve verzije je u toku.',
    points: [
      {
        titre: 'Za tren oka',
        texte: 'Manje od 150 ms od prečice do selekcije, snimak odmah u međuspremniku.',
      },
      {
        titre: 'Svi režimi',
        texte:
          'Ceo ekran, oblast, prozor, odloženo ili ponovljeno snimanje, više ekrana sa različitim DPI.',
      },
      {
        titre: 'Precizno do piksela',
        texte: 'Lupa, dimenzije uživo, pipeta i privlačenje uz prozore.',
      },
      {
        titre: 'Uređivač anotacija',
        texte: 'Strelice, oblici, tekst, numerisani koraci, marker, isecanje i zamućivanje.',
      },
      {
        titre: 'Biblioteka',
        texte:
          'Svi vaši snimci indeksirani, sa sličicama i pretragom po aplikaciji, naslovu i datumu.',
      },
      {
        titre: 'Ništa ne izlazi',
        texte: 'Aplikacija ne šalje nijedan mrežni zahtev: vaši snimci ostaju kod vas.',
      },
    ],
    legendes: [],
  },
  galerisu: {
    traduction: 'veverica',
    embleme: 'Veverica koja skuplja i čuva svoje blago, sa fotografijom u šapama.',
    categorie: 'Upravljanje fotografijama',
    accroche: 'Lokalni menadžer fotografija: vaša fototeka sređena, pronađena, zaštićena.',
    description:
      'Galerisu uvozi, razvrstava i pronalazi vaše fotografije, otkriva duplikate i šifruje osetljive slike. Njegova PostgreSQL baza je ugrađena: ništa ne treba instalirati, a prenosiva verzija staje na USB fleš.',
    points: [
      {
        titre: 'Uvoz i skeniranje',
        texte: 'Prevlačenje ili rekurzivno skeniranje fascikle, obrada u pozadini, WebP sličice.',
      },
      {
        titre: 'Duplikati i slične slike',
        texte: 'Tačni duplikati i vizuelno slične slike, pronađeni i grupisani.',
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
        titre: 'Šifrovanje i privatnost',
        texte: 'Šifrovane osetljive slike, privatna galerija i režim privatnosti jednim klikom.',
      },
      {
        titre: 'Ništa za instaliranje',
        texte:
          'Ugrađeni PostgreSQL, prenosiva verzija: podešavanja, slike i baza u jednoj fascikli.',
      },
    ],
    legendes: [],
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
          'Promenljive sa opsezima, okruženja, provere bez koda i izolovane JavaScript skripte.',
      },
      {
        titre: 'Kampanje testova',
        texte:
          'Kolekcija ili fascikla ponovljena jednom ili više puta, sa CSV ili JSON skupom podataka, uz praćenje uživo.',
      },
      {
        titre: 'Staze',
        texte: 'Nizovi zahteva nacrtani kao dijagram i izvršavani korak po korak.',
      },
      {
        titre: 'Iz komandne linije',
        texte: 'Komanda kodama za kontinuiranu integraciju: izlazni kodovi i JUnit izveštaj.',
      },
    ],
    legendes: [],
  },
};
