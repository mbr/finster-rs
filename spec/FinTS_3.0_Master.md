## [Seite 1](FinTS_3.0_Master.pdf#page=1)

![Bundesverband der Deutschen Volksbanken und Raiffeisenbanken e. V.; Bundesverband deutscher Banken e. V.; Bundesverband Öffentlicher Banken Deutschlands e. V.; Deutscher Sparkassen- und Giroverband e. V.; Verband deutscher Pfandbriefbanken e. V.; Die Deutsche Kreditwirtschaft](FinTS_3.0_Master_Herausgeber.png)

### FinTS Financial Transaction Services

Schnittstellenspezifikation

Hauptdokument

Herausgeber:<br>
Bundesverband deutscher Banken e.V., Berlin<br>
Deutscher Sparkassen- und Giroverband e.V., Bonn/Berlin<br>
Bundesverband der Deutschen Volksbanken und Raiffeisenbanken e.V., Berlin<br>
Bundesverband Öffentlicher Banken Deutschlands e.V., Berlin

Version: 3.0 FV Stand: 29.11.2018 Final Version

## [Seite 2](FinTS_3.0_Master.pdf#page=2)

## [Seite 3](FinTS_3.0_Master.pdf#page=3)

| Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument | Version:<br>3.0 FV | Kapitel:<br>I |
| --- | --- | --- |
| Kapitel: Einleitung<br>Abschnitt: FinTS V3.0 Dokumentenstruktur | Stand:<br>29.11.2018 | Seite:<br>3 |

Die vorliegende Schnittstellenspezifikation für eine automatisiert nutzbare multibankfähige
Banking-Schnittstelle (im Folgenden: Schnittstellenspezifikation) wurde im Auftrag der Deutschen Kreditwirtschaft entwickelt. Sie wird hiermit zur Implementation in Kunden- und Kreditinstitutssysteme freigegeben.

Die Schnittstellenspezifikation ist urheberrechtlich geschützt. Zur Implementation in Kunden-
und Kreditinstitutssysteme wird interessierten Herstellern unentgeltlich ein einfaches Nutzungsrecht eingeräumt. Im Rahmen des genannten Zwecks darf die Schnittstellenspezifikation auch - in unveränderter Form - vervielfältigt und zu den nachstehenden Bedingungen
verbreitet werden.

Umgestaltungen, Bearbeitungen, Übersetzungen und jegliche Änderung der Schnittstellenspezifikation sind untersagt. Kennzeichnungen, Copyright-Vermerke und Eigentumsangaben
dürfen in keinem Fall geändert werden.

Im Hinblick auf die Unentgeltlichkeit des eingeräumten Nutzungsrechts wird keinerlei Gewährleistung oder Haftung für Fehler der Schnittstellenspezifikation oder die ordnungsgemäße Funktion der auf ihr beruhenden Produkte übernommen. Die Hersteller sind aufgefordert, Fehler oder Auslegungsspielräume der Spezifikation, die die ordnungsgemäße Funktion oder Multibankfähigkeit von Kundenprodukten behindern, der Deutschen Kreditwirtschaft
zu melden. Es wird weiterhin ausdrücklich darauf hingewiesen, dass Änderungen der
Schnittstellenspezifikation durch Die Deutsche Kreditwirtschaft jederzeit und ohne vorherige
Ankündigung möglich sind.

Eine Weitergabe der Schnittstellenspezifikation durch den Hersteller an Dritte darf nur unentgeltlich, in unveränderter Form und zu den vorstehenden Bedingungen erfolgen.

Dieses Dokument kann im Internet abgerufen werden unter http://www.fints.org.

## [Seite 4](FinTS_3.0_Master.pdf#page=4)

| Kapitel:<br>I | Version:<br>3.0 FV | Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument |
| --- | --- | --- |
| Seite:<br>4 | Stand:<br>29.11.2018 | Kapitel: Einleitung<br>Abschnitt: FinTS V3.0 Dokumentenstruktur |

```text
Inhaltsverzeichnis

           Inhaltsverzeichnis ......................................................................................... 4

           I.       Einleitung ................................................................................................ 5
           I.1       FinTS V3.0 Dokumentenstruktur .................................................................. 5
           I.2       FinTS-Dokumente und deren Versionsstände............................................. 7

           II. Abkürzungsverzeichnis ......................................................................... 8

           III. FinTS-Definitionen ................................................................................ 12

           IV. Literaturhinweise .................................................................................. 16
```

## [Seite 5](FinTS_3.0_Master.pdf#page=5)

| Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument | Version:<br>3.0 FV | Kapitel:<br>I |
| --- | --- | --- |
| Kapitel: Einleitung<br>Abschnitt: FinTS V3.0 Dokumentenstruktur | Stand:<br>29.11.2018 | Seite:<br>5 |

### I. EINLEITUNG

FinTS steht für Financial Transaction Services und ist die Weiterentwicklung des
1996 erstmals von der Deutschen Kreditwirtschaft (DK) veröffentlichten Online-Banking Standards: "Homebanking Computer Interface (HBCI)".

Damals wie heute ist das Ziel dieses Standards die Vereinheitlichung der Schnittstelle zwischen dem Bankkunden - z. B. repräsentiert durch seine Finanzverwaltungs-Software oder mobile App - und einem oder mehreren Kreditinstituten in identischer Weise. Ziel ist dabei die Multibankfähigkeit.

Der Funktionsumfang von FinTS ist seit seiner ersten Veröffentlichung 1995 stark
angestiegen, um den Anforderungen des Marktes zu genügen: die dot.com Phase
hat mit zahlreichen neuen Geschäftsvorfällen im Wertpapierbereich den Standard
entscheidend geprägt, genauso wie die kontinuierliche Verfeinerung der Sicherheitstechnik.

Mit neuen Rollenmodellen und Kommunikationsmöglichkeiten geht der Standard
neue Wege und ermöglicht die Nutzung des Protokolls für alle elektronischen Vertriebswege. Ab der Version 3.0 wurde der FinTS-Standard neu gegliedert, um der
Unabhängigkeit der Legitimationsverfahren, der Geschäftsvorfälle und der Finanzdatenformate von dem zugrunde liegenden Protokoll gerecht zu werden. Die Einzeldokumente sind in einer Gesamtspezifikation mit dem Titel FinTS - Financial
Transaction Services – zusammengefasst.

Folgende HBCI- und FinTS-Versionen wurden von der Deutschen Kreditwirtschaft
bisher veröffentlicht:

HBCI V2.01
obsolet

HBCI V2.1
obsolet

HBCI V2.2
obsolet

FinTS V3.0
wird redaktionell gepflegt

FinTS V4.0
obsolet

FinTS V4.1
aktuelle FinTS-Version

### I.1 FinTS V3.0 Dokumentenstruktur

Einen Überblick über die Dokumentenstruktur bei FinTS V3.0 zeigt die folgende Abbildung:

## [Seite 6](FinTS_3.0_Master.pdf#page=6)

| Kapitel:<br>I | Version:<br>3.0 FV | Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument |
| --- | --- | --- |
| Seite:<br>6 | Stand:<br>29.11.2018 | Kapitel: Einleitung<br>Abschnitt: FinTS V3.0 Dokumentenstruktur |

![FinTS V3.0 Dokumentenstruktur](FinTS_3.0_Master_Seite_6.png)

<details>
<summary>FinTS V3.0 Dokumentenstruktur</summary>

```text
  Hauptdokument                                Formals              Rückmeldungen




           Messages                                Messages
     Geschäftsvorfälle                    Finanzdatenformate




   Security HBCI                           Security PIN/TAN        Security Secoder

                                                    
                Haubner 

                                                                        Haubner 

                xxxxxxxxxx:
                                                                        xxxxxxxxxx:
                            xxxxxxxx
                                                                                    xxxxxxxx
                1    2      3   4   5
                                                                        1    2      3   4   5
                6    7      8   9   0
                                                                        6    7      8   9   0
                                C   R


DK-                                                                                     C   R


                Secoder                   chipTAN   mobileTAN           Secoder
Signaturkarte
```

</details>

Die einzelnen Bände beschreiben folgende Inhalte der FinTS-Spezifikation

**[Datenformate]** In den FinTS-Geschäftsvorfällen verwendete Finanzdatenformate wie z. B. SEPA pain messages

**[Formals]** Beschreibung des generellen FinTS-Protokolls

**[HBCI]** Spezifikation der Protokollstrukturen und Verfahren zum Sicherheitsverfahren HBCI

**[Master]** Dieses Dokument; zentrale Beschreibung der Dokumentenstruktur, der verwendeten Begriffe und Abkürzungen und der Literaturhinweise

**[Messages]** Fachliche Beschreibung aller multibankfähigen FinTS-Geschäftsvorfälle inkl. eines zugehörigen Data-Dictionary

**[PINTAN]** Spezifikation der Protokollstrukturen und Verfahren zum Sicherheitsverfahren PIN/TAN inkl. der Secoder-Integration

**[RM-Codes]** Beschreibung der verwendeten Rückmeldungscodes und deren Bedeutung für die FinTS-Versionen 3.0 und 4.1

**[Secoder]** Spezifikation der Protokollstrukturen und Verfahren für die Secoder-Integration als Alternatives Sicherheitsverfahren

## [Seite 7](FinTS_3.0_Master.pdf#page=7)

| Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument | Version:<br>3.0 FV | Kapitel:<br>I |
| --- | --- | --- |
| Kapitel: Einleitung<br>Abschnitt: FinTS-Dokumente und deren Versionsstände | Stand:<br>29.11.2018 | Seite:<br>7 |

### I.2 FinTS-Dokumente und deren Versionsstände

Die folgende Auflistung enthält die jeweils aktuellen Versionen der einzelnen Dokumente. Die Versionsbezeichnung ändert sich nur, wenn eine neue FinTS-Version
publiziert wird, ansonsten bezeichnet das Releasedatum den Stand des Dokumentes.

Über die in […] verwendeten Schlüsselwörter wird in der gesamten FinTS-Spezifikation auf diese Dokumente verwiesen.

[Datenformate]
Financial Transaction Services (FinTS) – Messages (Finanzdatenformate), Version 3.0 final version, 06.08.2010, Die Deutsche Kreditwirtschaft

[Formals]
Financial Transaction Services (FinTS) – Formals, Version 3.0 final version, 06.10.2017, Die Deutsche Kreditwirtschaft

[HBCI]
Financial Transaction Services (FinTS) – Security (Sicherheitsverfahren HBCI), Version 3.0 final version, 29.11.2018, Die Deutsche
Kreditwirtschaft

[Master]
Financial Transaction Services (FinTS) – Hauptdokument, Version
3.0 final version, 29.11.2018, Die Deutsche Kreditwirtschaft

[Messages]
Financial Transaction Services (FinTS) – Messages (Multibankfähige Geschäftsvorfälle), Version 3.0 final version, 07.08.2015, Die
Deutsche Kreditwirtschaft

[PINTAN]
Financial Transaction Services (FinTS) – Security (Sicherheitsverfahren PIN/TAN), Version 3.0 final version, 23.02.2018, Die Deutsche Kreditwirtschaft

[RM-Codes]
Financial Transaction Services (FinTS) – Rückmeldungscodes,
Version 3.0 / 4.1 final version, 26.09.2018, Die Deutsche Kreditwirtschaft

[Secoder]
Financial Transaction Services (FinTS) – Security (Alternative Sicherheitsverfahren), Version 3.0 final version, 22.01.2013, Die
Deutsche Kreditwirtschaft

## [Seite 8](FinTS_3.0_Master.pdf#page=8)

| Kapitel:<br>II | Version:<br>3.0 FV | Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument |
| --- | --- | --- |
| Seite:<br>8 | Stand:<br>29.11.2018 | Kapitel: Abkürzungsverzeichnis<br>Abschnitt: FinTS-Dokumente und deren Versionsstände |

### II. ABKÜRZUNGSVERZEICHNIS

```text
Abkürzung              Bedeutung
AC                     Access Condition
AEF                    Application Elementary File
AES                    Advanced Encryption Standard
AID                    Application Identifier
AIS(P)                 Account    Information   Service         (Provider),   Kontoinformations-
                       dienst(anbieter) gemäß PSD2
ASPSP                  Account Servicing Payment Service Provider, Kontoführender Zah-
                       lungsdienstleister gemäß PSD2
ATC                    Application Transaction Counter
AUT-SIG                Authentikations-Signatur
AZS                    Alternative ZKA-Sicherheitsverfahren
BaFin                  Bundesanstalt für Finanzdienstleistungsaufsicht
BPD                    Bankparameterdaten
BZÜ                    Beleggebundenes Zahlscheinüberweisungsformular
C                      Datenstruktur ist konditional
CBC                    Cipher Block Chaining
CID                    Cardholders Information Data (Kartenidentifikationsdaten der ZKA-
                       Chipkarte)
CLA                    Class Byte
CR                     Carriage-Return (Wagenrücklauf)
DDV                    DES-DES-Verfahren
DE                     Datenelement
DEG                    Datenelementgruppe
DF                     Dedicated File
DES                    Data Encryption Standard
DFÜ                    Synonym verwendet für „Datenkommunikation, die in Form von File
                       Transfer, E-Mail, Online-Nachrichtenaustausch etc. erfolgen kann
DK                     Die Deutsche Kreditwirtschaft (vormals ZKA)
DS                     Digitale Signatur (z. B. Schlüsselart)
DTA                    s. DTAUS
DTAUS                  Datensatzformat für den Inlandszahlungsverkehr (veröffentlicht in den
                       Bedingungen für die Beteiligung von Kunden am beleglosen Daten-
                       trägeraustausch mittels Disketten)
DTAZV                  Datensatzformat für den Auslandszahlungsverkehr
EBA                    European Banking Authority, europäische Bankenaufsicht
EBICS                  Electronic Banking Internet Communication Service, DK-Standard im
                       Firmenkundenbereich
EDIFACT                Electronic Data Interchange for Administration, Commerce and
```

## [Seite 9](FinTS_3.0_Master.pdf#page=9)

| Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument | Version:<br>3.0 FV | Kapitel:<br>II |
| --- | --- | --- |
| Kapitel: Abkürzungsverzeichnis<br>Abschnitt: FinTS-Dokumente und deren Versionsstände | Stand:<br>29.11.2018 | Seite:<br>9 |

```text
Abkürzung           Bedeutung
                    Transport
ECB                 Electronic Code Book


EF                  Elementary File
eIDAS               Verordnung über elektronische Identifizierung und Vertrauensdienste
                    für elektronische Transaktionen im Binnenmarkt (EU) Nr. 910/2014
EU                  Elektronische Unterschrift; basiert auf dem asymmetrischen RSA-
                    Verfahren
EWWU                Europäische Wirtschafts- und Währungsunion
FCI                 File Control Information
FCP                 File Control Parameters
FCS                 Frame Check Sequence
FinTS               Financial Transaction Services
FinTS3              Abkürzung für FinTS Version 3 und ggf. Sub-Versionen
FinTS4              Abkürzung für FinTS Version 4 und Sub-Versionen
FMD                 File Management Data
GD                  Gattungsdaten der Wertpapiermitteilungen
GD                  Gruppendatenelement
GDG                 Gruppendatenelementgruppe
HBCI                Homebanking Computer Interface
I                   Information (z. B. Schlüsselart)
ID                  Identifikationsmerkmal (Nummer oder alphanumerischer Code)
ISIN                International Securities Identification Number
ISO                 International Organisation for Standardisation
IV                  Initialisierungsvektor
KGK                 Key Generating Key
LF                  Line-Feed (neue Zeile)
M                   Datenstruktur muss vorhanden sein und ist inhaltlich korrekt zu füllen
MAC                 Message Authentication Code; Symmetrisches Verfahren zur Erzeu-
                    gung einer elektronischen Signatur (derzeit für die ZKA-Chipkarte ein-
                    gesetzt)
MaSI                Mindestanforderungen an die Sicherheit von Internet-Zahlungen
MF                  Master File
MFC                 Multifunktions-Chipkarte
MIME                Multipurpose Internet Mail Extensions
N                   Nachricht
N                   Nicht erlaubt (not allowed) (Datenstruktur darf nicht vorhanden sein)
O                   Datenstruktur ist optional
OBanking-PIN        Online-Banking-PIN
OID                 Object Identifier
```

## [Seite 10](FinTS_3.0_Master.pdf#page=10)

| Kapitel:<br>II | Version:<br>3.0 FV | Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument |
| --- | --- | --- |
| Seite:<br>10 | Stand:<br>29.11.2018 | Kapitel: Abkürzungsverzeichnis<br>Abschnitt: FinTS-Dokumente und deren Versionsstände |

```text
Abkürzung               Bedeutung
PIN                     Private Identifikationsnummer
PIS(P)                  Payment      Initiation Service          (Provider),    Zahlungsauslöse-
                        dienst(anbieter) gemäß PSD2
PIIS(P)                 Payment    Instrument  Issuing    Service   (Provider),            Karten-
                        herausgebender Zahlungsdienst(anbieter) gemäß PSD2
PSP                     Payment Service Provider, Zahlungsdienstleister (inkl. der Kreditinsti-
                        tute)
PKD                     Public-Key-Daten
PSD2                    Payment Service Directive 2, Zahlungsverkehrsrichtlinie 2
PSU                     Payment Service User, Zahlungsdienstnutzer
RAH                     RSA-AES-Hybridverfahren
RDH                     RSA-DES-Hybridverfahren
RFC                     Request for Comment
RSA                     Asymmetrischer Algorithmus für die elektronische Unterschrift (EU)
                        (vgl. MAC), benannt nach den Erfindern Rivest, Shamir und Adleman
RTS                     Regulatory Technical Standard der EBA
SCA                     Strong Customer Authentication, Starke Kundenauthentifizierung ge-
                        mäß PSD2
SECCOS                  Secure Chip Card Operating System
SecCmds                 Secoder-spezifische Kommandos
SEG                     Segment
SEPA                    Single Euro Payments Area
SEQ                     Sequenznummer
SF                      Segmentfolge
S-Fkt. (bzw. =)         Sicherheitsfunktion, kodiert (DE aus dem HBCI Signaturkopf)
SFI                     Short File Identifier
SHA                     Secure Hash Algorithm
SWIFT                   Society for Worldwide Interbanking Financial Communication
T                       Transaktion (z. B. Schlüsselart)
TAN                     Transaktionsnummer
TLS                     Transport Layer Security
TPP                     Third Party Provider, Drittdienstleister, Zahlungsdienstanbieter      ge-
                        mäß PSD2
UN/EDIFACT              s. EDIFACT
UPD                     Userparameterdaten
VisAuthSig              Visualisierungsbestätigungssignatur des Secoders
VisDataSig              Signaturdaten-Auftragssignatur des Secoders
WKN                     Wertpapierkennnummer
WM                      Wertpapiermitteilungen
WpHG                    Wertpapierhandelsgesetz
```

## [Seite 11](FinTS_3.0_Master.pdf#page=11)

| Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument | Version:<br>3.0 FV | Kapitel:<br>II |
| --- | --- | --- |
| Kapitel: Abkürzungsverzeichnis<br>Abschnitt: FinTS-Dokumente und deren Versionsstände | Stand:<br>29.11.2018 | Seite:<br>11 |

```text
Abkürzung           Bedeutung
XS2A-Interface      Access to Account Interface, Kontoserviceschnittstelle, Drittdienste-
                    schnittstelle
ZKA                 Zentraler Kreditausschuss
```

## [Seite 12](FinTS_3.0_Master.pdf#page=12)

| Kapitel:<br>III | Version:<br>3.0 FV | Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument |
| --- | --- | --- |
| Seite:<br>12 | Stand:<br>29.11.2018 | Kapitel: FinTS-Definitionen<br>Abschnitt: FinTS-Dokumente und deren Versionsstände |

### III. FINTS-DEFINITIONEN

```text
Begriff                 Bedeutung
Abholauftrag         Synonym: Informationsauftrag. Ein ➔Auftrag an das Kreditinstitut, zur
                     Bereitstellung und Übermittlung von Informationen (z. B. einen Konto-
                     auszug), in Abgrenzung zu transaktionsrelevanten Aufträgen (z. B.
                     Überweisungsauftrag), die nicht nur einen Informationsfluss, sondern
                     reale Transaktionen zur Folge haben.
Administrativer Teil Teil einer Nachricht, welcher die administrativen Segmente umfasst,
                     welche nicht zum ➔Auftragsteil gehören. Der administrative Teil einer
                     Nachricht wird zusammen mit dem Auftragsteil und der ➔Botensigna-
                     tur verschlüsselt.
Auftrag              Nutzdatensegment des Kunden an das Kreditinstitut, mit der ein
                     Transaktions- oder Abholauftrag erteilt wird. Dies kann ein bankfachli-
                     cher ➔Geschäftsvorfall oder ein FinTS-spezifischer administrativer
                     Vorgang sein.
Auftragskategorie Die ➔Aufträge, die der Kunde an das Kreditinstitut sendet, sind in die
                     Kategorien "Transaktion" (Auftrag für finanzielle Transaktion) und "In-
                     formation" (Auftrag zum Informationsabruf) eingeteilt.
Auftragssignaturen ➔Signaturen, welche die ➔elektronischen Signaturen des ➔Heraus-
                     gebers und der ➔Zeugen enthalten, die die Auftrags- / Antwortseg-
                     mente einer Nachricht signieren.
Auftragsteil         Teil einer Nachricht, welcher die bankfachlichen Aufträge bzw. die zu-
                     gehörigen Antwortdaten und die ➔Auftragssignaturen umfasst.
Auftrags-ID          (XML: DistSigsID), wird im Kontext Verteilter Signaturen (vgl. [For-
                     mals]) verwendet und ist gleichbedeutend mit der in den FinTS V3.0
                     PIN/TAN- und AZS-Verfahren verwendeten Auftragsreferenz
Benutzer             Eine natürliche Person, die als Inhaber oder Berechtigter eines Kontos
                     über ein Kundenprodukt/-endgerät Online-Banking betreibt (vgl. Kun-
                     de).
Benutzernachricht ➔Nachricht des Kunden an das Kreditinstitut, welche einen ➔Auf-
                     tragsteil mit ➔Aufträgen enthalten kann.
Bote                 Der Überbringer einer ➔Nachricht, welcher die ➔Kommunikation mit
                     dem ➔Kreditinstitut führt. Der Bote muss nicht notwendiger Weise
                     auch der ➔Herausgeber des ➔Auftragsteils sein, dies ist jedoch
                     möglich.
Botensignatur        ➔Signatur, welche die ➔elektronische Signatur des ➔Boten enthält.
                     Sie signiert den ➔Nachrichtenkopf und den ➔Nachrichtenkörper ei-
                     ner Nachricht.
Datenelement         FinTS V3.0: (DE) Atomarer Wert des FinTS-Formates (z. B. IBAN).
                     Funktionale Untereinheit einer ➔DEG.
                     Der Begriff Datenelement wird in FinTS4 als spezielle Form einer
                     XML-Struktur verwendet.
Datenelement-        FinTS V3.0: (DEG) Zu einer logischen und syntaktischen Einheit zu-
gruppe               sammengefasste ➔Datenelemente oder auch wieder DEGs (z. B.
                     Nachrichtenkopf). (Gegensatz: einfaches DE)
                     Der Begriff Datenelementgruppe wird in FinTS4 als spezielle Form ei-
                     ner XML-Struktur verwendet.
Datenstruktur        Oberbegriff für ➔Nachricht, ➔Segment, DE oder DEG (strukturierte
                     Dateneinheit beliebiger "Ebene").
                     In FinTS4 ist hiermit eine XML-Struktur gemeint.
Dialog               Eine Folge von zusammengehörigen Benutzer- und Institutsnachrich-
                     ten. Ein Dialog läuft synchron ab.
```

## [Seite 13](FinTS_3.0_Master.pdf#page=13)

| Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument | Version:<br>3.0 FV | Kapitel:<br>III |
| --- | --- | --- |
| Kapitel: FinTS-Definitionen<br>Abschnitt: FinTS-Dokumente und deren Versionsstände | Stand:<br>29.11.2018 | Seite:<br>13 |

```text
Begriff                Bedeutung

Elektronische Sig-      Kryptographisches Authentifikationsmerkmal, das auch zum Schutz
natur                   gegen Veränderungen der Nachrichten, z. B. bei der Datenübertra-
                        gung, dient. Hier im Einzelnen: Elektronische Unterschrift gemäß
                        DFÜ-Abkommen nach einem spezifizierten RAH-Verfahren oder sig-
                        naturgesetzkonform wie in [SigG] und [SigV] beschrieben.
FinTS                  Oberbegriff über alle HBCI- und FinTS-Versionen. Der Begriff FinTS4
                       bezeichnet als Sammelbegriff FinTS-Versionen ab V4.0.
Firewall               System zum Schutz privater Netzwerke vor Zugriffen aus dem Internet
Gateway                System, dass üblicherweise Daten zwischen zwei verschiedenen Pro-
                       tokollen aber auch Netzwerken austauscht
Geschäftsvorfall       ➔Auftrag, welcher bankfachlicher Natur ist.
Herausgeber            Der ➔Benutzer, welcher die ➔Aufträge innerhalb des ➔Auftragsteils
                       initiiert. Er kann den ➔Auftragsteil ggf. auch verschlüsseln.
Ini-Brief               Begleitbrief; handschriftlich unterschriebener öffentlicher Schlüssel,
                        der zu dessen Initialisierung an das Kreditinstitut gesandt wird.
Kommunikation           Austausch von FinTS-Nachrichten zwischen Kundensystem und Kre-
                        ditinstitut.
Kommunikations-         Eindeutige ID, mit der die Kunden- und die Kreditinstitutsseite die
referenz                Nachrichten einer Kommunikation eindeutig zuordnen können. Sowohl
                        die Kunden- wie auch die Kreditinstitutsseite verwaltet unabhängig
                        voneinander derartige Kommunikationsreferenzen.
Kopfteil                In definiertem Format vorangestellter "Header" (➔Nachrichtenkopf,
                        ➔Signatur ➔Verschlüsselungsdaten)
Kreditinstitut          Allgemeingültig für die Kreditinstitutsseite in Abgrenzung zur Kunden-
                        seite.
Kreditinstitutsauf-     ➔Auftragsteil einer ➔Kreditinstitutsnachricht
tragsteil
                   ➔Nachricht vom Kreditinstitut an den Kunden, die das Ergebnis der
Kreditinstitutsnach-
richt              ➔Aufträge des Kunden enthält.
                   ➔Kommunikationsreferenz, über die das Kreditinstitut die Nachrichten
Kreditinstitutsrefe-
renz               einer Kommunikation verwalten kann.
Kunde              Allgemeingültig für die Kundenseite in Abgrenzung zum ➔Kreditinsti-
                   tut
                   Rolle, in der ein ➔Benutzer im Rahmen einer Kommunikation auftritt
Kundenauftragsteil ➔Auftragsteil einer ➔Benutzernachricht

Kundenreferenz         ➔Kommunikationsreferenz, über die der Kunde die Nachrichten einer
                       Kommunikation verwalten kann.
Nachricht              Sende- bzw. Empfangseinheit. Es sind ➔Benutzernachrichten und
                       ➔Kreditinstitutsnachrichten zu unterscheiden.
Nachrichtenkörper      Der Teil einer ➔Nachricht, welcher hinter dem ➔Nachrichtenkopf
                       (verschlüsselt oder unverschlüsselt) eingestellt wird.
Nachrichtenkopf        Der Teil einer ➔Nachricht, welcher immer unverschlüsselt übertragen
                       wird. Er enthält für die Weiterverarbeitung benötigte Steuerinformatio-
                       nen.
öffentlicher           RSA-Public-Key
Schlüssel
PC-Banking             Online-Banking per Online-DFÜ-Dialog mit dem Kreditinstitut vom PC
                       aus (in Abgrenzung zu Browser-basiertem Banking, das mit einem
                       TAN-Verfahren, also auch ohne Eigenintelligenz für z. B. die Bildung
                       der ➔elektronischen Signatur betrieben werden kann).
```

## [Seite 14](FinTS_3.0_Master.pdf#page=14)

| Kapitel:<br>III | Version:<br>3.0 FV | Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument |
| --- | --- | --- |
| Seite:<br>14 | Stand:<br>29.11.2018 | Kapitel: FinTS-Definitionen<br>Abschnitt: FinTS-Dokumente und deren Versionsstände |

```text
Begriff                   Bedeutung
privater Schlüssel         RSA-Private-Key
Proxy                     Begriff wird in Zusammenhang von Firewalls benutzt, bei denen über
                          Systeme einer Firewall auf Internet-Dienste zugegriffen wird
Secoder                   Unter Secoder wird eine neue Generation von DK Chipkarten-lesern
                          verstanden, bei denen die Möglichkeit besteht, in einem so genannten
                          Applikationsmodus Transaktionsdaten auf sichere Weise im Display
                          anzuzeigen und mit Hilfe einer Bankensig-naturkarte zu signieren. Zur
                          Signaturbildung wird die Signatur-Anwendung auf der Karte verwen-
                          det. Im Rahmen der vorlie-genden Spezifikation wird ein Secoder als
                          Basis vorausgesetzt und durchgängig als „Secoder“ bezeichnet.
Secoder Metadata          (Secoder-) MetaData oder Metadaten werden als Eingangs-
                          schnittstelle zur Secoder-Anwendungsfunktion im Kundensystem be-
                          nutzt. Sie entsprechen fachlich den Parameterstrukturen DSx, wie sie
                          in den Data Confirmations des Secoders definiert sind.
                          In FinTS4 werden die Metadaten im Rahmen der Struktur
                          SecurityMethodParam/SupportedMethod/Secoder/
                          SecoderSignatureParam/SecoderVisualizationParams ab-
                          gebildet.
                          Die Metadaten werden von der Secoder-Anwendungsfunktion ver-
                          wendet und in ein logisches Secoder-Protokoll eingebettet, das phy-
                          sisch wiederum z. B. über PC/SC abgewickelt wird.
                          Durch den Einsatz dieser Metadaten muss die Online-Banking-
                          Applikation selbst kein Wissen bzgl. Protokoll und konkreter Da-
                          tenschnittstelle zum Secoder besitzen.
Secoder-                  Anwendungsfunktion, welche auf Basis übergebener Metadaten einen
Anwendungsfunk-           z. B. über PC/SC angeschlossenen Secoder protokoll-und datenmä-
tion                      ßig bedienen kann. Die Secoder-Anwendungsfunktion kann eine
                          Komponente einer Finanzmanagementsoftware bzw. im Browserkon-
                          text ein Java Applet oder PlugIn sein. Teile der Secoder-
                          Anwendungsfunktion können sich auch auf einem Web-oder Applica-
                          tion-Server befinden.
Secoder-                  Alternativer Begriff für Secoder-Signaturen. Bei Secoder-Signaturen
Kryptogramm               fließen in die Secoder-Kryptogrammbildung die durch den Kunden be-
                          stätigten               Daten             (VisData)             ein.

Secoder-                  Diese Secoder-spezifischen Kommandos werden an der Schnittstelle
spezifische               zwischen Secoder-Anwendungsfunktion und dem Secoder selbst z. B.
Kommandos                 über PC/SC ausgetauscht. Beispiele hierfür sind „Select Application“
(SecCmds)                 oder „Data Confirmation“.
Segment                   FinTS V3.0: (SEG) ➔Datenelementgruppe mit einer herausgehobe-
                          nen Bedeutung im Aufbau einer ➔Nachricht (z. B. Auftrag oder Nach-
                          richtenkopf).
                          Der Begriff Segment wird in FinTS4 als spezielle Form einer XML-
                          Struktur verwendet.
Signatur                  ➔elektronische Signatur; ➔Signatur-Segment
Signatur-Segment          Segment, welches eine ➔elektronische Signatur und alle weiteren für
                          die Verarbeitung notwendigen Werte enthält.

Syntaxzeichen             Zeichen mit besonderer Bedeutung im Rahmen der XML-Syntax (z. B.
                          "<" und „>“als Begrenzer eines XML-Tagbezeichners).
Unterschrift              Wenn nicht ausdrücklich anders vermerkt, sind hierunter ➔elektroni-
                          sche Signaturen (RSA-EU) zu verstehen.
User                      ➔Benutzer
```

## [Seite 15](FinTS_3.0_Master.pdf#page=15)

| Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument | Version:<br>3.0 FV | Kapitel:<br>III |
| --- | --- | --- |
| Kapitel: FinTS-Definitionen<br>Abschnitt: FinTS-Dokumente und deren Versionsstände | Stand:<br>29.11.2018 | Seite:<br>15 |

```text
Begriff               Bedeutung
Verschlüsselungs-     Segment, welches verschlüsselte Daten und alle weiteren für deren
daten                 Verarbeitung notwendigen Werte enthält.
VisAuthSig            Visualisierungsauthentikationssignatur (auch VisAuth-Signatur) des
                      Secoders. Diese Signatur dient bei Verwendung der Secoder-
                      Applikationen „aut“ und „sig“ zum Nachweis gegenüber dem Kreditin-
                      stitut, dass – falls ein Secoder am Kundenendgerät angeschlossen
                      war – dieser sich zum Zeitpunkt der VisData-Signatur im Applikati-
                      onsmodus befunden hat.
VisData               Analog der Secoder-Spezifikation wird hierunter der Aufbau der zu
                      signierenden Daten im Secoder, d. h. zwischen Lesereinheit und
                      Chipkarte verstanden.
VisDataSig            (auch VisData-Signatur)Signatur über den VisData-Bereich des Seco-
                      ders.
WWW-Server            auch Webserver, System, das den Zugriff auf Daten über ➔http er-
                      laubt
Zeuge                 ➔Benutzer, welcher ggf. den ➔Auftragsteil zusätzlich zum ➔Her-
                      ausgeber signiert.
```

## [Seite 16](FinTS_3.0_Master.pdf#page=16)

| Kapitel:<br>IV | Version:<br>3.0 FV | Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument |
| --- | --- | --- |
| Seite:<br>16 | Stand:<br>29.11.2018 | Kapitel: Literaturhinweise<br>Abschnitt: FinTS-Dokumente und deren Versionsstände |

### IV. LITERATURHINWEISE

Über die in […] verwendeten Schlüsselwörter wird in der gesamten FinTS-Spezifikation auf diese Dokumente verwiesen.

Als Bezugsquelle für RFC-Dokumente kann z. B. ftp://ftp.eunet.de/pub verwendet werden.

**[AES]** Federal Information Processing Standards 197 v. 26. November 2001, National Institute of Standards and Technology (NIST)

**[DF_NOTEPAD]** Anwendung Notepad für SECCOS 6, Version 1.0 vom 10.11.2006, Die Deutsche Kreditwirtschaft

**[DFÜ]** Abkommen über die Datenfernübertragung zwischen Kunden und Kreditinstituten (DFÜ-Abkommen), Zentraler Kreditausschuss, 2001

**[DFÜ-Abkommen]** Anlage 3 der Schnittstellenspezifikation für die Datenfernübertragung zwischen Kunde und Kreditinstitut gemäß DFÜ-Abkommen „Spezifikation der Datenformate“, in der jeweils höchsten Version, derzeit Version 2.6 – Die Deutsche Kreditwirtschaft

sowie

Kryptographische Verfahren des deutschen Kreditgewerbes für die Elektronische Unterschrift und für die Verschlüsselung im Rahmen der Kunde-Bank-Kommunikation in: Anlage 1 der Schnittstellenspezifikation für die Datenfernübertragung zwischen Kunde und Kreditinstitut gemäß DFÜ-Abkommen – Spezifikation für die EBICS-Anbindung, Version 2.5, 16.05.2011

**[DINSIG]** Chipcards with digital signature application/function according to SigG and SigV, Part 4: Basic Security Services, DIN V66291-4 vom 14. September 2001

**[DK Krypto]** ZKA Kryptographie – Teil 1: Empfohlene kryptographische Algorithmen, Version 1.0

**[DTAUS]** Bedingungen für den Datenträgeraustausch (DTAUS0), Anhang 4, Zentraler Kreditausschuss, 2002

**[DTAZV]** Auslandszahlungsverkehr im Datenaustausch zwischen Kunde und Bank (DTAZV), gültig ab 1. Juli 2003, Deutsche Bundesbank

**[EBS 204]** IBAN: International Bank Account Number (EBS 204), hrsg. v. European Committee for Banking Standards, November 1996 (http://www.ecbs.org/download.html)

## [Seite 17](FinTS_3.0_Master.pdf#page=17)

| Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument | Version:<br>3.0 FV | Kapitel:<br>IV |
| --- | --- | --- |
| Kapitel: Literaturhinweise<br>Abschnitt: FinTS-Dokumente und deren Versionsstände | Stand:<br>29.11.2018 | Seite:<br>17 |

**[EBS 204]** International Bank Account Number (IBAN), European Banking Standard EBS 204, Version 3.2, hrsg. v. European Committee for Banking Standards, August 2003 (http://www.ecbs.org)

**[EU-Richtlinie]** Richtlinie 1999/93/EG des Europäischen Parlaments und des Rates vom 13. Dezember 1999 über gemeinschaftliche Rahmenbedingungen für elektronische Signaturen, Amtsblatt der Europäischen Gemeinschaften v. 19.01.2000

**[HHD]** Schnittstellenspezifikation für die ZKA Chipkarte – HandHeld-Device (HHD) zur TAN-Erzeugung, Version 1.4, 07.05.2010, Die Deutsche Kreditwirtschaft

**[HHD-Belegung]** ZKA TAN-Generator – Belegungsrichtlinien für das chipTAN-Verfahren, Version 1.4.1, Final Version, 08.02.2017, Die Deutsche Kreditwirtschaft

**[HHD-Erweiterung]** HHD-Erweiterung für unidirektionale Kopplung, Version 1.4 Final Version, 07.05.2010, Zentraler Kreditausschuss

**[ISIS/MTT]** ISIS/MTT (Industrial Signature Interoperability and MailTrusT Specification / MailTrusT) Version 1 – Part 1: Certificate and CRL Profiles.

**[ISO 639.3]** ISO 639.3:2007: Code for the representation of names of languages – Part 1: Alpha-2 code (http://lcweb.loc.gov/standards/iso639-2/iso639jac.html)

**[ISO 3166]** ISO 3166-1:2006: Code for the representation of names of countries and their subdivisions - Part 1: Country code (http://www.din.de/gremien/nas/nabd/iso3166ma/ )

**[ISO 3166]** ISO 3166-1:1996: Code for the representation of names of countries and their subdivisions - Part 1: Country code (http://www.unece.org/trade/lcode/loc99.zip oder http://www.iso.org/iso/home/standards/country\_codes/country\_na mes\_and\_code\_elements.htm)

**[ISO 4217]** ISO 4217:1995: Codes for the representation of currencies and funds

**[ISO 6166]** ISO 6166: International Securities Numbering System

**[ISO 8601]** ISO 8601:2000: Data elements and interchange formats – Information interchange -- Representation of dates and times

**[ISO 8859]** ISO 8859-1:1987: Information processing - 8 bit single-byte coded graphic character sets - Part 1: Latin alphabet No. 1

**[ISO 9362]** ISO 9362: Bank Identifier Code (BIC)

## [Seite 18](FinTS_3.0_Master.pdf#page=18)

| Kapitel:<br>IV | Version:<br>3.0 FV | Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument |
| --- | --- | --- |
| Seite:<br>18 | Stand:<br>29.11.2018 | Kapitel: Literaturhinweise<br>Abschnitt: FinTS-Dokumente und deren Versionsstände |

**[ISO 9796]** ISO 9796:2010 Information technology - Security techniques - Digital signature scheme giving message recovery

**[ISO 9796-2]** ISO 9796-2:2010 Information technology - Security techniques - Digital signature scheme giving message recovery – Part 2: Mechanisms using a hash-function[ISO 10116] ISO 10116:2006 Information technology Security techniques - Modes of operation for an n-bit block cipher algorithm

**[ISO 10383]** ISO 10383: Market Identifier Code (MIC)

**[ISO 13616]** ISO 13616: Banking and related services - International Bank Account Number (IBAN)

**[ISO 15022-1]** ISO 15022-1:1999 Securities - Scheme for messages (Data Field Dictionary) - Part 1: Data field and message design rules and guidelines (http://www.iso15022.org)

**[ISO 15022-2]** ISO 15022-2:1999 Securities - Scheme for messages (Data Field Dictionary) - Part 2: Maintenance of the Data Field Dictionary and Catalogue of Messages (http://www.iso15022.org)

**[KT-KONZEPT]** Schnittstellenspezifikation für die DK-Chipkarte, Konzept für die Unterstützung der Signatur-Anwendung der DK-Chipkarte durch das Internet-Kundenterminal, Version 1.0, 15. Februar 2002

**[KT-SIG]** Schnittstellenspezifikation für die DK-Chipkarte, Spezifikation des Internet-Kundenterminals für die Unterstützung der Signatur-Anwendung der DK-Chipkarte (ZKA-SIG-API), Version 2.0, 10. März 2008

**[Laden GK]** HBCI - Homebanking Computer Interface – Laden der GeldKarte, Konzept – Version 1.0, Zentraler Kreditausschuss, 17. Juli 2002

**[Länderverz]** Länderverzeichnis für die Zahlungsbilanzstatistik der Bundesrepublik Deutschland, Deutsche Bundesbank, Januar 2002 (http://www.bundesbank.de/melde/aussenwirtschaft/download/schl uessel/laenderverzeichnis\_0102.pdf)

**[MaSI]** Rundschreiben 4/2015 - Mindestanforderungen an die Sicherheit von Internet-Zahlungen (MaSI), Bundesanstalt für Finanzdienstleistungsaufsicht, 03.05.2015

**[PSD2]** Richtlinie (EU) 2015/2366 des Europäischen Parlaments und des Rates vom 25.11.2015 über Zahlungsdienste im Binnenmarkt

**[PKCS1]** PKCS #1: RSA Cryptography Standard, Version 2.0, RSA Laboratories, October 1998 (http://www.rsasecurity.com/rsalabs/pkcs/pkcs-1/)

## [Seite 19](FinTS_3.0_Master.pdf#page=19)

| Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument | Version:<br>3.0 FV | Kapitel:<br>IV |
| --- | --- | --- |
| Kapitel: Literaturhinweise<br>Abschnitt: FinTS-Dokumente und deren Versionsstände | Stand:<br>29.11.2018 | Seite:<br>19 |

**[RFC 1951]** DEFLATE Compressed Data Format Specification version 1.3, May 1996 (ftp://ftp.isi.edu/in-notes/rfc1951.txt)

**[Richtl. ZV]** Richtlinien für einheitliche Zahlungsverkehrsvordrucke und Merkblätter für neutrale Zahlungsverkehrsvordrucke

**[RSA]** R. Rivest, A. Shamir, L. Adleman: A method for obtaining digital signatures and public key cryptosystems, Communications of the ACM, vol. 21 no. 2, 1978.

**[RTS-SCA]** Regulatory Technical Standards for strong customer authentication and common and secure open standards of communication, European Banking Authority, Final Version, 27.11.2018

**[SECCOS-6]** Interface Specifications for the SECCOS ICC Secure Chip Card Operating System (SECCOS) Version 6.2.1, 11.11.2009

**[SECCOS-7]** Interface Specifications for the SECCOS ICC Secure Chip Card Operating System (SECCOS) Version 7, 07.04.2014

**[Secoder]** Secoder – Connected Mode Reader Applications, Version 2.2 Final Version, 05.08.2011, Zentraler Kreditausschuss

**[SHA-256]** Federal Information Processing Standards Publication 180-2 2002 August 1, (http://csrc.nist.gov/publications/fips/fips180-2/fips180-2.pdf)

**[SigG]** Gesetz über Rahmenbedingungen für elektronische Signaturen und zur Änderung weiterer Vorschriften v. 16. Mai 2001, Bundesgesetzblatt Jahrgang 2001, Teil I Nr. 22

**[SigV]** Verordnung zur elektronischen Signatur v. 16. November 2001, Bundesgesetzblatt Jahrgang 2001, Teil I Nr. 59

**[SIG 203]** IBAN: Standard Implementation Guidelines (SIG 203), hrsg. v. European Committee for Banking Standards, November 1996 (http://www.ecbs.org/download.html)

**[S.W.I.F.T.]** http://www.swift.com

**[SWIFT]** S.W.I.F.T. Standards Release Guide 2002

**[TR 201]** Register of European Account Numbers, Technical Report TR 201, Version 2.1, hrsg. v. European Committee for Banking Standards, September 1999 (http://www.ecbs.org)

**[X3.92]** ANSI X3.92-1981 (R1987): Data Encryption Algorithm

**[X3.106]** ANSI X3.106-1983 (R1996): Data Encryption Algorithm, Modes of operation

## [Seite 20](FinTS_3.0_Master.pdf#page=20)

| Kapitel:<br>IV | Version:<br>3.0 FV | Financial Transaction Services (FinTS)<br>Dokument: Hauptdokument |
| --- | --- | --- |
| Seite:<br>20 | Stand:<br>29.11.2018 | Kapitel: Literaturhinweise<br>Abschnitt: FinTS-Dokumente und deren Versionsstände |

**[X9.23]** ANSI X9.23-1995 (R1995): Financial Institution Encryption of Wholesale Financial Messages

**[X509]** RFC 3039: Internet X.509 Public Key Infrastructure Qualified Certificates Profile

**[ZKASIG]** Schnittstellenspezifikation für die DK-Chipkarte, Digital Signature Application, Version 1.3.1, 10. März 2011
