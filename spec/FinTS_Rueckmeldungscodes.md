## [Seite 1](FinTS_Rueckmeldungscodes.pdf#page=1)

![Bundesverband der Deutschen Volksbanken und Raiffeisenbanken e. V.; Bundesverband deutscher Banken e. V.; Bundesverband Öffentlicher Banken Deutschlands e. V.; Deutscher Sparkassen- und Giroverband e. V.; Verband deutscher Pfandbriefbanken e. V.; Die Deutsche Kreditwirtschaft](FinTS_Rueckmeldungscodes_Herausgeber.png)

### FinTS Financial Transaction Services Schnittstellenspezifikation

Rückmeldungscodes<br>
Ergänzung zum Band „FinTS Formals“

Herausgeber:<br>
Bundesverband deutscher Banken e.V., Berlin<br>
Deutscher Sparkassen- und Giroverband e.V., Bonn/Berlin<br>
Bundesverband der Deutschen Volksbanken und Raiffeisenbanken e.V., Berlin<br>
Bundesverband Öffentlicher Banken Deutschlands e.V., Berlin

Version: 3.0 / 4.x FV Stand: 03.02.2026 FV

## [Seite 2](FinTS_Rueckmeldungscodes.pdf#page=2)

Die vorliegende Schnittstellenspezifikation für eine automatisiert nutzbare multibankfähige
Banking-Schnittstelle (im Folgenden: Schnittstellenspezifikation) wurde im Auftrag der Deutschen Kreditwirtschaft entwickelt. Sie wird hiermit zur Implementation in Kunden- und Kreditinstitutssysteme freigegeben.

Die Schnittstellenspezifikation ist urheberrechtlich geschützt. Zur Implementation in Kunden-
und Kreditinstitutssysteme wird interessierten Herstellern unentgeltlich ein einfaches Nutzungsrecht eingeräumt. Im Rahmen des genannten Zwecks darf die Schnittstellenspezifikation auch - in unveränderter Form - vervielfältigt und zu den nachstehenden Bedingungen
verbreitet werden.

Umgestaltungen, Bearbeitungen, Übersetzungen und jegliche Änderung der Schnittstellenspezifikation sind untersagt. Kennzeichnungen, Copyright-Vermerke und Eigentumsangaben
dürfen in keinem Fall geändert werden.

Im Hinblick auf die Unentgeltlichkeit des eingeräumten Nutzungsrechts wird keinerlei Gewährleistung oder Haftung für Fehler der Schnittstellenspezifikation oder die ordnungsgemäße
Funktion der auf ihr beruhenden Produkte übernommen. Die Hersteller sind aufgefordert, Fehler oder Auslegungsspielräume der Spezifikation, die die ordnungsgemäße Funktion oder Multibankfähigkeit von Kundenprodukten behindern, der Deutschen Kreditwirtschaft zu melden.
Es wird weiterhin ausdrücklich darauf hingewiesen, dass Änderungen der Schnittstellenspezifikation durch Die Deutsche Kreditwirtschaft jederzeit und ohne vorherige Ankündigung möglich sind.

Eine Weitergabe der Schnittstellenspezifikation durch den Hersteller an Dritte darf nur unentgeltlich, in unveränderter Form und zu den vorstehenden Bedingungen erfolgen.

Dieses Dokument kann im Internet abgerufen werden unter http://www.fints.org.

## [Seite 3](FinTS_Rueckmeldungscodes.pdf#page=3)

### Versionsführung

Das vorliegende Dokument wurde von folgenden Personen erstellt bzw. geändert:

| Name | Organisation | Datum | Version | Dokumente | Anmerkungen |
| --- | --- | --- | --- | --- | --- |
| Haubner | für SIZ | 11.04.2013 | 2.2<br>3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2013-04-11 Final Version.doc | Initialversion |
| Haubner | für SIZ | 12.09.2013 | 2.2<br>3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2013-09-12 final version.doc | Neue RM-Codes |
| Haubner | für SIZ | 09.05.2014 | 2.2<br>3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2014-05-09 final version.doc | Neue RM-Codes |
| Haubner | für SIZ | 11.05.2017 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2017-05-11\_ final\_version.doc | Neue RM-Codes, speziell starke Authentifizierung und Instant Payments |
| Haubner | für SIZ | 06.10.2017 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2017-10-06\_ FV.doc | Neue RM-Codes und<br>Klarstellungen zur SCA |
| Haubner | für SIZ | 23.02.2018 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2018-02-23\_ FV.doc | Neue RM-Codes und<br>Klarstellungen zur SCA |
| Haubner | für SIZ | 26.09.2018 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2018-09-26\_ FV.doc | Neue RM-Codes |
| Mindnich | SIZ | 22.07.2019 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2019-07-22\_ FV.doc | Neuer RM-Code |
| Mindnich | SIZ | 07.07.2021 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2021-07-07\_ FV.doc | Neue RM-Codes |
| Mindnich | SIZ | 27.03.2023 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2023-03-27\_ FV.doc | Neue RM-Codes |
| Mindnich | SIZ | 19.12.2024 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2024-12-19\_ FV.doc | Neue RM-Codes zu<br>VOP |
| Mindnich | SIZ | 29.05.2025 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2025-05-29\_ FV.doc | Neue RM-Codes |
| Mindnich | SIZ | 19.08.2025 | 3.0<br>4.1 | FinTS\_4.1\_Rückmeldungscodes Rel. 2025-08-19\_ FV.doc | Neue RM-Codes |

### Änderungen gegenüber der Vorversion:

Hinzufügungen und Änderungen sind im Dokument in dieser Farbe und zusätzlich
durch Unterstreichung und einen Randbalken markiert. Löschungen sind aufgrund
der besseren Übersichtlichkeit nur durch einen Randbalken markiert. Hypertextlinks

## [Seite 4](FinTS_Rueckmeldungscodes.pdf#page=4)

sind in dieser Farbe markiert. Falls sich die Kapitelnummerierung geändert hat, bezieht sich die Kapitelangabe auf die neue Nummerierung. Aufgrund der umfangreichen Textumstellungen wurden nicht alle Änderungen markiert.

### Releasedatum 11.05.2017

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung1 | Art2 | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Erfolgsmeldungen | B.1 | 0480 | E | RM=0100: Ausweitung auch auf Kreditinstitut |
| 2 | Warnungen | B.3 | 0449 | E | RM=3051: Zeitüberschreitung bei Auftrag |
| 3 |  | B.3 | 0480 | E | RM: 3075: Starke Authentifizierung ab<br>dem %1 erforderlich |
| 4 |  | B.3 | 0480 | E | RM=3076: Keine starke Authentifizierung erforderlich |
| 5 |  | B.3 | 0482 | E | RM=3045: SEPA Instant Payment Statusabfrage HKIPS veranlassen |
| 6 |  | B.3 | 0482 | E | RM=3046: Überprüfen Sie Ihre Umsätze |
| 7 | Fehlermeldungen | B.4 | 0456 | E | RM=9357: Zertifikat erwartet |
| 8 |  | B.4 | 0480 | E | RM: 9075: Dialog abgebrochen – starke<br>Authentifizierung erforderlich |
| 9 |  | B.4 | 0481 | E | RM=9185: HBCI-/FinTS-Version nicht<br>unterstützt |

### Releasedatum 06.10.2017

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Warnungen | B.3 | 0496 | E | RM=3077:Verwendung gehärteter Browser erforderlich |
| 2 | Fehlermeldungen | B.4 | 0496 | E | RM=9077: Dialog abgebrochen - gehärteter Browser erforderlich |
| 3 | Prozessbeispiele | C.2 | 0496 | Ä | Generalisieren durch Ersetzen des Begriffes „iTAN“ durch „TANalt“ |

### Releasedatum 06.02.2018

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Warnungen | B.3 |  |  |  |
| 2 | Fehlermeldungen | B.4 | 0502 | Ä | RM=9000: Status indifferent<br>Ergänzen der Belegung des Parameters<br>P1 mit der Segmentkennung der nächsten auszuführenden Bestandsabfrage. |
| 3 | Prozessbeispiele | C.7 | 0502 | E | Prozessbeispiel zu RM-Code=9000 |

### Releasedatum 26.09.2018

1
nur zur internen Zuordnung
2
F = Fehler; Ä = Änderung; K = Klarstellung; E = Erweiterung

## [Seite 5](FinTS_Rueckmeldungscodes.pdf#page=5)

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Warnungen | B.3 | 0506 | E | RM=3078: Unregistriertes FinTS-Produkt – nur zugelassen bis %1 |
| 2 |  |  | 0506 | E | RM=3079: Bitte an SW-Hersteller wenden |
| 3 |  |  | 0506 | E | RM=3361: Das verwendete Sicherheitsverfahren darf nur noch bis %1 genutzt<br>werden |
| 4 | Fehlermeldungen | B.4 | 0506 | E | RM=9078: Dialog abgebrochen –FinTS-Produkt ist nicht registriert |
| 5 |  |  | 0506 | E | RM=9361: Das verwendete Sicherheitsverfahren ist nicht mehr zulässig |

### Releasedatum 22.07.2019

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Warnungen | B.3 | 0510 | E | RM=3081: Bei der nächsten Dialoginitialisierung sind vom Kundenprodukt zwingend die neuen Parameterdaten zu beachten |

### Releasedatum 07.07.2021

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Erfolgsmeldungen | B.2 | 0512 | E | RM=0900: Sicherheitsfreigabe gültig |
| 2 | Warnungen | B.3 | 0512 | E | RM=3955: Sicherheitsfreigabe erfolgt<br>über anderen Kanal |
| 3 |  |  | 0512 | E | RM=3956: Starke Kundenauthentifizierung noch ausstehend |
| 4 |  |  | 0512 | E | RM=3957: Auf Push Nachricht warten |
| 5 |  |  | 0512 | E | RM=3958 Freigabe-Anwendung unterstützt das gewählte Verfahren nicht |
| 6 | Fehlermeldungen | B.4 | 0519 | E | RM= 9997: Zurzeit Wartungsarbeiten:<br>Bei der nächsten Dialoginitialisierung<br>sind vom Kundenprodukt zwingend die<br>neuen Parameterdaten zu beachten |

### Releasedatum 27.03.2023

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Erfolgsmeldungen | B.1 | 0533 | E | RM=0021: Auftrag geändert und freigegeben |
| 2 | Fehlermeldungen | B.4 | 0419 | E | Nachtrag: RM= 9391: Neue Kundensystem-ID holen;<br>Der Rückmeldecode wurde bereits am<br>23.03.2012 unter der Nr. P10 in den<br>Changes veröffentlicht, aber bisher nicht<br>in das Dokument aufgenommen. |

### Releasedatum 19.12.2024

## [Seite 6](FinTS_Rueckmeldungscodes.pdf#page=6)

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Erfolgsmeldungen | B.1 | 0546 | E | RM=0025: Keine Namensabweichung<br>bzw.<br>RM=0025: Namensabgleich wird noch<br>nicht durchgeführt |
| 2 | Warnungen | B.3 | 0546 | E | RM=3090: Ergebnis Namensabgleich<br>prüfen<br>RM=3094: Namensabgleich ist komplett |
| 3 |  |  | 0546 | E | RM=3091: VOP-Ausführungsauftrag<br>nicht benötigt |
| 4 |  |  | 0546 | E | RM=3092: Namensabgleich erforderlich<br>ab dem %1 |
| 5 |  |  | 0546 | E | RM=3093: Namensabgleich ist noch in<br>Bearbeitung |
| 6 |  |  | 0546 | E | RM=3094: Namensabgleich ist komplett |
| 7 |  |  | 0546 | E | RM=3945: Freigabe kann nicht erteilt<br>werden |
| 8 | Fehlermeldungen | B.4 | 0546 | E | RM=9076: Namensabgleich erforderlich |

### Releasedatum 29.05.2025

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Warnungen | B.3 | 0549 | E | Nutzung des VOP-RM-Codes 3090 für<br>Opt-Out:<br>RM=3090: Aufklärungstext beachten |
| 2 | Fehlermeldungen | B.4 | 0551 | E | RM=9255: Echtzeitlimit überschritten |

### Releasedatum 19.08.2025

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Warnungen | B.3 | 0556 | E | RM=3042: Es liegt keine Rückmeldung<br>der Empfängerbank vor |
| 2 | Fehlermeldungen | B.4 | 0555 | E | RM=9250: Namensabgleich nicht möglich. Bitte später erneut oder über Opt-Out einreichen |

### Releasedatum 03.02.2026

| lfd.<br>Nr. | Kapitel | Kapitelnummer | Kennung | Art | Beschreibung |
| --- | --- | --- | --- | --- | --- |
| 1 | Warnungen | B.3 | 0560 | E | RM=3095: Kein VOP-Prüfergebnis vorhanden |

## [Seite 7](FinTS_Rueckmeldungscodes.pdf#page=7)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>A |
| --- | --- | --- |
| Kapitel: Vorbemerkungen<br>Abschnitt: Erfolgsmeldungen | Stand:<br>03.02.2026 | Seite:<br>5 |

```text
Inhaltsverzeichnis

    Versionsführung ................................................................................................. 1

    Änderungen gegenüber der Vorversion: .......................................................... 1

    Inhaltsverzeichnis ............................................................................................... 5

    A. Vorbemerkungen .......................................................................................... 6

    B. Code-Bedeutungen ....................................................................................... 7
         B.1     Erfolgsmeldungen ......................................................................................... 8
         B.2     Hinweise ....................................................................................................... 10
         B.3     Warnungen ................................................................................................... 10
         B.4     Fehlermeldungen ......................................................................................... 17

    C. Prozessbeispiele ......................................................................................... 26
         C.1     Wechsel des Schlüssels bzw. Sicherheitsprofils des Benutzers ............. 26
                 C.1.1 RM=3340 „Karte erneuern. Benutzerschlüssel noch gültig bis
                       %1“   26
                 C.1.2 RM=3345 „Profilwechsel Chipkarte (RDHx) durchführen bis %1“ ....... 26
         C.2     TANalt Selbst- und Zwangsumstellung...................................................... 26
                 C.2.1 RM=3950 "Änderung auf ein anderes TAN-Verfahren ist im
                       Internet-Banking möglich" .................................................................. 27
                 C.2.2 RM=3951 " Änderung auf ein anderes TAN-Verfahren ist im
                       Internet-Banking erforderlich" ............................................................. 28
                 C.2.3 RM=3952 "Erfolgreicher Prozessschritt bei der Selbstumstellung" ..... 28
                           C.2.3.1      Optionale Anzeige des Datums der TANalt-Abkündigung ...............29
                           C.2.3.2      Handlungsanweisung zur Einschränkung der ausführbaren
                                        Geschäftsvorfälle ..............................................................................29
         C.3     Optimierung des Kartentauschs bei chipTAN ........................................... 30
                 C.3.1 Erinnerung im Rahmen der Dialoginitialisierung ................................. 31
                 C.3.2 Anzeige der Kartennummer bei der Challenge-Anforderung) ............. 31
         C.4     Entsperren der PIN bei mobile-TAN ........................................................... 31
         C.5     Verpflichtende Verwendung eines Secoders............................................. 31
         C.6     Änderung von Anmeldedaten ..................................................................... 32
         C.7     RM-Code=9000 – Parameter P1 „Segmentkennung“ ................................ 32
```

## [Seite 8](FinTS_Rueckmeldungscodes.pdf#page=8)

| Kapitel:<br>A | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>6 | Stand:<br>03.02.2026 | Kapitel: Vorbemerkungen<br>Abschnitt: Erfolgsmeldungen |

### A. VORBEMERKUNGEN

Dieses Dokument enthält die Code-Bedeutungen der FinTS Rückmeldungscodes.
Das Konzept der Rückmeldungscodes selbst ist in [Formals] für FinTS3 bzw. FinTS4
beschrieben.

Die hier beschriebenen Code-Bedeutungen spiegeln die am Markt verwendeten
Codes wider und werden bei Bedarf fortlaufend ergänzt. Zusätzliche Code-Beispiele
finden sich in den Spezifikationen der Geschäftsvorfälle der jeweiligen FinTS-Versionen 3.0 bzw. 4.1 direkt bei den jeweiligen Geschäftsvorfalldefinitionen.

Die Nummernbereiche [0900-0999], [3900-3999] und [9900-9999] stellen Ausnahmen zum FinTS Rückmeldungskonzept dar. Diese konnten ursprünglich individuell
festgelegt werden. Durch die gemeinsame Verwendung dieser Codes z. B. im Rahmen des PIN/TAN Zwei-Schritt-Verfahrens wurden diese Nummernbereiche jedoch
auch institutsübergreifend genutzt. Daher werden alle auftretenden Code-Bedeutungen in diesem Dokument gelistet, auch wenn diese an manchen Stellen unterschiedliche Bedeutung haben.

Zahlreiche Rückmeldungscodes erfordern eine definierte Reaktion des Kundenprodukts z. B. durch Ausführen bestimmter FinTS-Geschäftsvorfälle. Für einige komplexere Szenarien, die sich durch die Kombination von Rückmeldungen ergeben, sind
in Abschnitt C Prozessbeispiele aufgeführt.

## [Seite 9](FinTS_Rueckmeldungscodes.pdf#page=9)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Erfolgsmeldungen | Stand:<br>03.02.2026 | Seite:<br>7 |

### B. CODE-BEDEUTUNGEN

Im Folgenden sind die Bedeutungen der einzelnen Rückmeldungscodes und – wenn
möglich – die entsprechenden Reaktionsvorschriften beschrieben.

### Im Rahmen der Reaktionsvorschriften werden folgende Abkürzungen (Segmentkennungen verwendet):

| FinTS3 | FinTS4 | Geschäftsvorfallsbezeichnung |
| --- | --- | --- |
| HKIPS | noch offen | SEPA Instant Payment Statusabfrage |
| HKMTA | ChangeMobilePhoneConnection | Mobilfunkverbindung ändern |
| HKMTF | ActivateMobilePhoneConnection | Mobilfunkverbindung freischalten |
| HKMTR | RegisterMobilePhoneConection | Mobilfunkverbindung registrieren |
| HKPAE | ChangePIN | PIN ändern |
| HKPSA | RevokePINBlock | PIN-Sperre aufheben |
| HKPSP | BlockPIN | PIN-Sperre |
| HKTAB | DisplayTANGeneratorList | TAN-Generator anzeigen, Bestand |
| HKTAU | ChangeTANGenerator | TAN-Generator an- bzw. ummelden |
| HKTSY | SynchronizeTANGenerator | TAN-Generator Synchronisierung |

## [Seite 10](FinTS_Rueckmeldungscodes.pdf#page=10)

| Kapitel:<br>B | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>8 | Stand:<br>03.02.2026 | Kapitel: Code-Bedeutungen<br>Abschnitt: Erfolgsmeldungen |

### B.1 Erfolgsmeldungen

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 0010 | Entgegengenommen | Nachricht<br>Auftragsliste<br>Auftrag |  | Umfang der Prüfung<br>ist kreditinstitutsspezifisch.<br>Mindestanforderung:<br>physisch korrekt<br>empfangen;<br>Status ist nicht<br>rechtsverbindlich. | Nachricht entgegengenommen<br>Auftrag entgegengenommen<br>Auftrag zur Ausführung weitergeleitet |
| 0010 | Auftrag entgegengenommen | Segment |  |  |  |
| 0020 | Ausgeführt | Auftrag |  | Abschluss der Verarbeitung | Auftrag ausgeführt |
| 0020 | TAN-Liste Nr. %1 aktiviert | Auftrag | TAN-Listennummer |  |  |
| 0020 | PIN-Sperre erfolgreich | Auftrag |  |  |  |
| 0020 | PIN-Sperre aufgehoben | Auftrag |  |  |  |
| 0020 | PIN geändert | Auftrag |  |  |  |
| 0020 | TAN-Liste gesperrt | Auftrag |  |  |  |
| 0021 | Auftrag geändert und freigegeben | Auftrag |  | Eine zusätzliche Freigabe nach Änderung<br>eines Auftrags ist<br>nicht mehr notwendig. | Das Ausführungsdatum wurde geändert<br>und die SRZ-Datei<br>freigegeben. |
| 0025 | Keine Namensabweichung | Auftrag |  |  |  |
| 0025 | Namensabgleich wird<br>noch nicht durchgeführt | Auftrag |  | Gilt nur für Kreditinstitute, die in der VOP-Migrationsphase die<br>VOP-Verarbeitung<br>zwar laut BPD anbieten, aber noch keine<br>Prüfergebnisse zurückliefern.<br>Der weitere VOP-Ablauf entspricht dem<br>Ablauf bei keiner Namensabweichung. |  |
| 0030 | Auftrag empfangen-Sicherheitsfreigabe erforderlich | Auftrag |  |  |  |
| 0030 | Auftrag empfangen-Sicherheitsfreigabe erforderlich und Auftragsstorno möglich | Auftrag |  |  |  |
| 0031 | Auftragsstorno durchgeführt | Auftrag |  |  |  |
| 0040 | Letzter Dialog endete am<br>%1 um %2 | Dialog | Datum,<br>Uhrzeit |  | Letzter Dialog endete<br>am 06.10.2017 um<br>11:21 |
| 0041 | Falls Datum/Uhrzeit nicht<br>korrekt, wenden Sie sich<br>an Ihren Berater unter<br>%1 bzw. %2 | Dialog | eMail-Adresse, Telefon |  | Falls Datum/Uhrzeit<br>nicht korrekt, wenden<br>Sie sich bitte an Ihren<br>Berater unter:<br>030/123456-4444 |
| 0090 | TAN OK (%1) | Element | TAN |  |  |

## [Seite 11](FinTS_Rueckmeldungscodes.pdf#page=11)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Erfolgsmeldungen | Stand:<br>03.02.2026 | Seite:<br>9 |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 0100 | Beendet | Dialog |  | Bestätigung der Dialogbeendigung des<br>Benutzers oder des<br>Kreditinstituts | Dialog beendet |
| 0900 | TAN gültig | Element |  |  |  |
| 0900 | Sicherheitsfreigabe gültig | Auftrag |  |  |  |
| 0901 | PIN gültig | Element |  |  |  |
| 0950-0999 | Individuell | Alle |  | Institutsindividuelle<br>Rückmeldung | Individuell |

## [Seite 12](FinTS_Rueckmeldungscodes.pdf#page=12)

| Kapitel:<br>B | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>10 | Stand:<br>03.02.2026 | Kapitel: Code-Bedeutungen<br>Abschnitt: Hinweise |

### B.2 Hinweise

Hinweise werden nur in [FinTS4] verwendet.

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 1010 | Es liegen neue Kontoinformationen vor | Nachricht |  |  |  |
| 1040 | BPD nicht mehr aktuell,<br>aktuelle Version enthalten. | Nachricht |  |  |  |
| 1050 | UPD nicht mehr aktuell,<br>aktuelle Version enthalten. | Nachricht |  |  |  |
| 1060 | Teilweise liegen Hinweise<br>vor | Nachricht<br>Auftragsliste |  | in einer Nachricht ist<br>mindestens ein Auftrag mit Hinweisen<br>enthalten |  |
| 1950-1999 | Individuell | Alle | individuell | Institutsindividuelle<br>Rückmeldung | individuell |

### B.3 Warnungen

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 3000 | Auftrag nur teilweise ausgeführt | Auftrag |  |  |  |
| 3010 | Nicht verfügbar | Auftrag |  |  | zurzeit keine Börsenkurse abrufbar<br>Keine neuen Einträge<br>im Statusprotokoll<br>Information wird zurzeit nicht angeboten<br>Wertpapierdatei ist<br>bereits aktuell |
| 3020 | Korrigiert, da nicht mehr<br>aktuell | Element | Neuer Inhalt |  | BIC veraltet. Der neue<br>BIC lautet... |
| 3021 | IBAN %1 / BIC %2 für<br>Auftrag | Auftrag | P1: IBAN<br>P2: BIC | Bei Konvertierung<br>Konto/BLZ nach<br>IBAN/BIC im Rahmen<br>der SEPA-Migration |  |
| 3030 | Korrigiert, da ungültig | Element | Neuer Inhalt |  | Datum ist kein Buchungstag. Der Auftrag wird ausgeführt<br>am... |
| 3040 | Es liegen weitere Informationen vor | Auftrag | Aufsetzpunkt | Wiederaufsetzen<br>möglich<br>(z. B. Abholauftrag<br>siehe [Formals]) | Auftrag nur teilweise<br>ausgeführt |
| 3042 | Es liegt keine Rückmeldung der Empfängerbank<br>vor | Auftrag |  | Während der Ausführungsfrist des IP-Auftrags trifft keine<br>Antwortnachricht der<br>Bank des Zahlungsempfängers ein. Das<br>Auftraggeberkonto<br>wird in den Ursprungszustand versetzt. |  |

## [Seite 13](FinTS_Rueckmeldungscodes.pdf#page=13)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Warnungen | Stand:<br>03.02.2026 | Seite:<br>11 |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 3045 | SEPA Instant Payment<br>Statusabfrage HKIPS<br>veranlassen | Auftrag |  |  |  |
| 3046 | Überprüfen Sie Ihre Umsätze | Auftrag |  |  |  |
| 3050 | Nicht mehr aktuell.<br>Wird noch bis zum %1<br>Tage akzeptiert | Auftrag<br>Element | Datum |  | Auftragsversion ist<br>veraltet. Bitte Kundenprodukt aktualisieren<br>Öffentlicher Schlüssel<br>des Kreditinstituts ist<br>nicht mehr aktuell |
| 3051 | Zeitüberschreitung bei<br>außerbörslichem Direkthandel | Auftrag |  |  |  |
| 3060 | Teilweise liegen Warnungen vor | Nachricht<br>Auftragsliste |  | in einer Nachricht ist<br>mindestens ein Auftrag mit Warnungen<br>enthalten | Sammelauftrag<br>konnte nur teilweise<br>verarbeitet werden<br>(auf Auftragsebene<br>sollten die Codes<br>3210 bzw. 3220 gesendet werden) |
| 3070 | Neuanlage einer PIN,<br>TAN-Liste oder -Generator für Benutzer %1<br>schlug fehl | Auftrag | Benutzerkennung |  |  |
| 3071 | Die Benachrichtigung des<br>Autorisierungssystems<br>für Benutzer %1 schlug<br>fehl | Auftrag | Benutzerkennung |  |  |
| 3072 | Neue Anmeldedaten -<br>bitte berücksichtigen | Nachricht | z. B. P1:<br>Benutzerkennung<br>z. B. P2:<br>Kunden-ID<br>z. B. P3:<br>Anmeldename | Im Kundenprodukt<br>müssen bestehende<br>Daten überschrieben<br>werden | Einführung einer<br>neuen Benutzerkennung |
| 3075 | Starke Authentifizierung<br>ab dem %1 erforderlich | Nachricht | Datum | Eine schwache Authentifizierung ohne<br>TAN wird vom Institut<br>nur noch bis zum %1<br>akzeptiert |  |
| 3076 | Keine starke Authentifizierung erforderlich | Nachricht |  |  |  |
| 3077 | Verwendung gehärteter<br>Browser erforderlich | Nachricht |  |  |  |
| 3078 | Unregistriertes FinTS-Produkt – nur zugelassen<br>bis %1 | Dialoginitialisierungsnachricht | Datum | Das verwendete<br>FinTS-Produkt darf<br>nur noch bis %1 ohne<br>Registrierung genutzt<br>werden |  |
| 3079 | Bitte an SW-Hersteller<br>wenden | Dialoginitialisierungsnachricht |  | Gemeinsam mit 3078<br>und 9078 |  |
| 3080 | Es liegen weitere Informationen vor | Nachricht<br>Auftragsliste<br>Auftrag |  |  |  |

## [Seite 14](FinTS_Rueckmeldungscodes.pdf#page=14)

| Kapitel:<br>B | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>12 | Stand:<br>03.02.2026 | Kapitel: Code-Bedeutungen<br>Abschnitt: Warnungen |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 3081 | Aktualisierte Parameterdaten beachten | Auftrag |  | Bei der nächsten Dialoginitialisierung sind<br>vom Kundenprodukt<br>zwingend die neuen<br>Parameterdaten zu<br>beachten | Auftragsversion wird<br>nicht mehr unterstützt.<br>Andere Version lt.<br>BPD verwenden |
| 3090 | Ergebnis Namensabgleich prüfen | Auftrag |  | Es sind Namensabweichungen aufgetreten, die der Kunde<br>vor der Freigabe des<br>Auftrags prüfen soll. |  |
| 3090 | Aufklärungstext beachten | Auftrag |  | Es wird ein Aufklärungstext hinsichtlich<br>des Verzichts auf<br>eine VOP-Prüfung<br>(Opt-Out) übertragen,<br>die der Kunde vor der<br>Freigabe des Auftrags beachten soll. |  |
| 3091 | VOP-Ausführungsauftrag<br>nicht benötigt | Auftrag |  | Es sind keine Namensabweichungen<br>aufgetreten. Der<br>Kunde kann den Auftrag im PIN/TAN-Verfahren ohne parallele Einreichung eines HKVPA freigeben. |  |
| 3092 | Namensabgleich erforderlich ab dem %1 | Nachricht<br>Auftrag | Datum | Eine Einreichung von<br>Zahlungsverkehrsaufträgen ohne<br>HKVPP/HKVPA bzw.<br>HKVOO wird vom<br>Institut nur noch bis<br>zum %1 akzeptiert |  |
| 3093 | Namensabgleich ist noch<br>in Bearbeitung | Auftrag |  | Bei Polling mit Aufsetzpunkt wird dem<br>Kundenprodukt mitgeteilt, dass die VOP-Prüfung noch nicht<br>vollständig abgeschlossen ist |  |
| 3094 | Namensabgleich ist komplett | Auftrag |  | Bei Polling mit Aufsetzpunkt wird dem<br>Kundenprodukt mitgeteilt, dass die VOP-Prüfung vollständig<br>abgeschlossen ist |  |
| 3095 | Kein VOP-Prüfergebnis<br>vorhanden | Nachricht<br>Auftrag |  | Zusätzliches Kennzeichen dafür, dass<br>fachlich kein VOP-Prüfergebnis vorliegen kann (z.B. SRZ-Lastschrift) und die<br>entsprechenden Felder nicht befüllt werden. |  |
| 3210 | Auftrag angenommen,<br>fehlerhafte Einzelpositionen | Auftrag | Nummer<br>der Position | wird i.d.R. bei Sammelaufträgen (siehe<br>[Messages]) verwendet |  |

## [Seite 15](FinTS_Rueckmeldungscodes.pdf#page=15)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Warnungen | Stand:<br>03.02.2026 | Seite:<br>13 |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 3220 | Auftrag ausgeführt, fehlerhafte Einzelpositionen | Auftrag | Nummer<br>der Position | wird i.d.R. bei Sammelaufträgen (siehe<br>[Messages]) verwendet |  |
| 3230 | Die Zahlung erfolgt an<br>neue Empfänger-Konto-<br>/Bankverbindung | Auftrag |  |  |  |
| 3260 | Sammler unvollständig<br>verarbeitet. 1 Satz fehlerhaft. | Auftrag |  |  |  |
| 3290 | Die eingegebene Bankleitzahl ist ungültig | Element |  |  |  |
| 3290 | Der eingegebene BIC ist<br>ungültig | Element |  |  |  |
| 3310 | Mehrfache Unterzeichnung durch identischen<br>Benutzer nicht zulässig | Nachricht<br>Auftragsliste |  |  |  |
| 3310 | Ini-Brief erforderlich | Nachricht |  |  |  |
| 3320 | Ini-Brief nicht erforderlich | Nachricht |  |  |  |
| 3330 | Schlüssel liegen bereits<br>vor | Nachricht |  | Doppelte Schlüsseleinreichung durch<br>den Benutzer |  |
| 3340 | Karte erneuern. Benutzerschlüssel noch gültig<br>bis zum %1. | Nachricht | Ablaufdatum |  |  |
| 3340 | RDH-2-Kundenschlüssel<br>neu generieren und einreichen. Wird noch bis<br>zum %1 akzeptiert. | Nachricht | Datum |  |  |
| 3345 | Profilwechsel Chipkarte<br>(RDHx) durchführen bis<br>%1 | Nachricht | Datum |  |  |
| 3345 | Sicherheitsprofilwechsel<br>auf RDH-x durchführen.<br>RDH-x-Kundenschlüssel<br>neu generieren und einreichen. RDH-y wird noch<br>bis zum %1 akzeptiert. | Nachricht | Datum |  |  |
| 3361 | Sicherheitsverfahren nur<br>noch zulässig bis %1 | Dialoginitialisierungsnachricht | Datum | Das verwendete Sicherheitsverfahren<br>darf nur noch bis %1<br>genutzt werden |  |
| 3390 | Doppeleinreichung Signatur-ID %1 | Nachricht | Signatur-ID |  |  |
| 3300 | Kein Schlüssel verfügbar.<br>Keine Signatur von Kreditinstitutsnachrichten | Nachricht |  |  |  |
| 3710 | Bei Beträgen &gt; 50.000<br>EUR ist eine AWV-Meldung erforderlich | Auftrag |  |  |  |
| 3810 | Zusätzlich Datei %1 abholen | Alle | Dateiname |  | Aktualisierte BLZ-Datei liegt bereit |
| 3810 | Zusätzlich Datei abholen | Alle |  |  | Aktualisierte BLZ-Datei liegt bereit |
| 3820 | Prüfen Sie zu gegebener<br>Zeit den Orderstatus | Auftrag |  |  |  |
| 3900 | Mitteilung ohne Text erhalten. | Auftrag |  |  |  |

## [Seite 16](FinTS_Rueckmeldungscodes.pdf#page=16)

| Kapitel:<br>B | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>14 | Stand:<br>03.02.2026 | Kapitel: Code-Bedeutungen<br>Abschnitt: Warnungen |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 3910 | TAN wurde nicht verbraucht | Element |  |  |  |
| 3911 | Bitte neue TAN-Liste aktivieren | Nachricht<br>Auftragsliste |  |  |  |
| 3912 | neue TAN-Liste wird automatisch verschickt | Nachricht<br>Auftragsliste |  |  |  |
| 3913 | TAN wurde verbraucht | Element |  |  |  |
| 3914 | neue TAN-Liste aktivieren | Nachricht<br>Auftragsliste |  |  |  |
| 3914 | TAN Vorrat kritisch | Nachricht<br>Auftragsliste |  |  |  |
| 3915 | neue TAN-Liste aktiviert | Nachricht<br>Auftragsliste |  |  |  |
| 3916 | PIN muss wegen erstmaliger Anmeldung zwangsweise geändert werden | Nachricht<br>Auftragsliste |  |  |  |
| 3917 | Alte TAN-Liste ist infolge<br>der Aktivierung einer<br>neuen TAN-Liste ungültig | Nachricht<br>Auftragsliste |  |  |  |
| 3918 | Kompetenz nicht ausreichend-weitere TAN erforderlich | Nachricht<br>Auftragsliste |  |  |  |
| 3918 | Kompetenz nicht ausreichend-weitere Signatur<br>erforderlich | Nachricht<br>Auftragsliste |  |  |  |
| 3918 | PIN-Entsperren erforderlich | Nachricht<br>Auftragsliste |  |  |  |
| 3920 | Zugelassene Ein- und<br>Zwei-Schritt-Verfahren für<br>den Benutzer (+Rückmeldungsparameter) | Nachricht<br>Auftragsliste | Sicherheitsfunktion,<br>kodiert |  |  |
| 3921 | Zugelassene AZS-Verfahren für den Benutzer (+Rückmeldungsparameter) | Nachricht<br>Auftragsliste | Sicherheitsfunktion,<br>kodiert |  |  |
| 3931 | PIN gesperrt. Entsperren<br>mit GV “PIN-Sperre aufheben” möglich | Nachricht<br>Auftragsliste |  |  |  |
| 3931 | TAN-Generator %1 gesperrt. Führen Sie ggf.<br>eine TAN-Gen.-<br>Synchronisation durch | Nachricht<br>Auftragsliste | Kartennummer (opt.) | Es muss ein HKTSY<br>mit der geforderten<br>Kartennummer durchgeführt werden. |  |
| 3932 | Bitte führen Sie zunächst<br>eine PIN-Änderung durch | Nachricht<br>Auftragsliste |  | Es ist die Durchführung eines HKPAE<br>bzw. DKPAE erforderlich. |  |
| 3933 | TAN-Generator gesperrt,<br>Synchronisierung erfordert Kartennummer %1 | Nachricht<br>Auftragsliste | Kartennummer (opt.) | Es muss ein HKTSY<br>mit der geforderten<br>Kartennummer durchgeführt werden. |  |

## [Seite 17](FinTS_Rueckmeldungscodes.pdf#page=17)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Warnungen | Stand:<br>03.02.2026 | Seite:<br>15 |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 3933 | Bitte verwenden Sie die<br>Karte %1 | Nachricht<br>Auftragsliste | Kartennummer (opt.) | Es muss ein HKTSY<br>mit der geforderten<br>Kartennummer durchgeführt werden. |  |
| 3934 | Bitte eine Karte zur Verwendung mit chipTAN zulassen | Nachricht<br>Auftragsliste | P1: Kartennummer<br>P2: TAN-Medienkennung | Es ist eine TAN-Generator-Anmeldung mittels HKTAU<br>erforderlich. |  |
| 3935 | Bitte eine Karte zur Verwendung mit chipTAN zulassen | Nachricht<br>Auftragsliste |  | Es kann eine TAN-Generator-Anmeldung mittels HKTAB<br>und HKTAU durchgeführt werden. |  |
| 3936 | Die neuen Funktionen<br>stehen erst nach einer erneuten Anmeldung zur<br>Verfügung | Nachricht<br>Auftragsliste |  |  |  |
| 3938 | Ihr Zugang ist vorläufig<br>gesperrt-bitte PIN-Sperre<br>aufheben | Nachricht<br>Auftragsliste |  | Es ist die Durchführung eines HKPSA<br>erforderlich |  |
| 3939 | mobileTAN-Freischaltung<br>erforderlich. SMS-Freischaltcode wurde<br>versendet | Nachricht<br>Auftragsliste |  | Die Freischaltung mittels HKMTF ist erforderlich. |  |
| 3940 | Reservierte TAN wurde<br>entwertet | Element |  |  |  |
| 3940 | Zur PIN-Änderung stehen<br>folgende TAN-Medien zur<br>Verfügung: %1 … %5 | Nachricht<br>Auftragsliste | 1 bis 5<br>TAN-Medien-Kennungen | Es ist die Durchführung z. B. eines<br>HKPAE/DKPAE bzw.<br>HKPSA/DKPSA erforderlich |  |
| 3941 | Zur PIN-Änderung stehen<br>folgende Rufnummern<br>zur Verfügung: %1 … %5 | Nachricht<br>Auftragsliste | 1 bis 5 x<br>Rufnummer<br>verschleiert | Es ist die Durchführung z. B. eines<br>HKPAE/DKPAE bzw.<br>HKPSA/DKPSA erforderlich |  |
| 3942 | Freischaltung einer Mobilfunkverbindung zwingend erforderlich | Nachricht<br>Auftragsliste |  | Die Freischaltung mittels HKMTF ist erforderlich. |  |
| 3944 | Bitte benutzen Sie die erhaltene Folgekarte %1<br>zur TAN-Erzeugung | Nachricht<br>Auftragsliste | Kartennummer (opt) | Nach turnusmäßigem<br>Kartentausch |  |
| 3945 | Freigabe kann nicht erteilt werden | Auftrag |  | Bezug HKTAN: Der<br>eingereichte HKTAN<br>ist entwertet Der ZV-Auftrag soll erneut mit<br>einem neuen HKTAN<br>in Verbindung mit einem HKVPA eingereicht werden. |  |
| 3950 | Die Selbstumstellung auf<br>ein anderes Sicherheitsverfahren ist möglich | Nachricht<br>Auftragsliste | P1 bis P9:<br>Sicherheitsfunktion | Je nach Verfahren<br>Auswahl eines Registrierungs-GV. | z. B. HKMTF |
| 3951 | Die Selbstumstellung auf<br>ein anderes Sicherheitsverfahren ist erforderlich | Nachricht<br>Auftragsliste | P1 bis P9:<br>Sicherheitsfunktion | Je nach Verfahren<br>Auswahl eines Registrierungs-GV. | z. B. HKMTF |

## [Seite 18](FinTS_Rueckmeldungscodes.pdf#page=18)

| Kapitel:<br>B | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>16 | Stand:<br>03.02.2026 | Kapitel: Code-Bedeutungen<br>Abschnitt: Warnungen |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 3952 | Erfolgreicher Prozessschritt bei der Selbstumstellung | Nachricht<br>Auftragsliste | P1 bis P9<br>Text | Mitteilungen über<br>Umstellungsprozess | Brief mit Registrierungscode wurde verschickt |
| 3955 | Sicherheitsfreigabe erfolgt über anderen Kanal | Nachricht<br>Auftragsliste |  |  |  |
| 3956 | Starke Kundenauthentifizierung noch ausstehend | Nachricht<br>Auftragsliste |  |  |  |
| 3957 | Auf Push Nachricht warten | Nachricht<br>Auftragsliste |  |  |  |
| 3958 | Freigabe-Anwendung unterstützt das gewählte<br>Verfahren nicht | Nachricht<br>Auftragsliste |  |  |  |
| 3960-3999 | Individuell | Alle | individuell | Institutsindividuelle<br>Rückmeldung | individuell |

## [Seite 19](FinTS_Rueckmeldungscodes.pdf#page=19)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Fehlermeldungen | Stand:<br>03.02.2026 | Seite:<br>17 |

### B.4 Fehlermeldungen

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 9000 | Status indifferent | Nachricht<br>Auftragsliste<br>Auftrag | Segmentkennung | Institutsinterne Verarbeitung ist fehlerhaft.<br>Es ist unklar, ob die<br>Nachricht oder der<br>Auftrag verarbeitet<br>wurde | Ausführung einer<br>SEPA-Überweisung<br>ungewiss: AUsführen<br>eines HKCAZ, um die<br>aktuellen Umsätze<br>abzurufen. |
| 9010 | Verarbeitung nicht möglich | Nachricht<br>Auftragsliste<br>Auftrag |  |  | Benutzernachricht zu<br>umfangreich<br>Verarbeitungssystem<br>nicht verfügbar<br>Auftrag zurzeit nicht<br>änderbar<br>Löschung eines Auftrags ist nicht mehr<br>möglich, weil dessen<br>Ausführung bereits<br>eingeleitet wurde |
| 9010 | Auth.-Serveranfrage<br>schlug fehl, bitte wenden<br>Sie sich an Ihren Berater<br>%1 | Nachricht | Name |  |  |
| 9010 | TAN-Index-Anfrage<br>schlug fehl. Kein TAN-Index verfügbar | Nachricht<br>Auftragsliste |  |  |  |
| 9020 | Antwort zu groß | Nachricht |  | Benutzernachricht ok,<br>aber Kreditinstitutsantwort kann intern<br>nicht verarbeitet werden | Zu viele Tagesauszüge; Bereich eingrenzen |
| 9021 | IBAN %1 / BIC %2<br>konnte nicht ermittelt werden | Auftrag | P1: IBAN<br>P2: BIC | Fehler bei Konvertierung von Konto/BLZ<br>nach IBAN/BIC im<br>Rahmen der SEPA-Migration |  |
| 9030 | Fehler bei Entschlüsselung | Nachricht<br>Auftragsliste |  |  | Falsches Verschlüsselungsverfahren<br>oder -version |
| 9030 | Auftrag abgelehnt. Bitte<br>entsperren Sie zuerst<br>Ihre PIN! | Nachricht<br>Auftragsliste |  |  |  |
| 9040 | Fehler bei Dekomprimierung | Nachricht<br>Auftragsliste |  |  | Falsches Komprimierungsverfahren<br>oder -version |
| 9040 | Authentifizierung des Einreichers fehlerhaft - Auftrag abgelehnt | Nachricht<br>Auftragsliste |  |  |  |
| 9040 | Authentifizierung des Einreichers fehlt - Auftrag<br>abgelehnt | Nachricht<br>Auftragsliste |  |  |  |
| 9050 | Teilweise fehlerhaft | Nachricht<br>Auftragsliste |  | in einer Nachricht ist<br>mindestens ein fehlerhafter Auftrag enthalten |  |

## [Seite 20](FinTS_Rueckmeldungscodes.pdf#page=20)

| Kapitel:<br>B | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>18 | Stand:<br>03.02.2026 | Kapitel: Code-Bedeutungen<br>Abschnitt: Fehlermeldungen |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 9075 | Dialog abgebrochen -<br>starke Authentifizierung<br>erforderlich | Nachricht |  | Eine schwache Authentifizierung ohne<br>TAN wird vom Institut<br>nicht mehr zugelassen |  |
| 9076 | Namensabgleich erforderlich | Nachricht<br>Auftrag |  | Zahlungsaufträge<br>ohne HKVPP/HKVPA<br>bzw. HKVOO werden<br>vom Institut nicht<br>mehr zugelassen |  |
| 9077 | Dialog abgebrochen –<br>gehärteter Browser erforderlich | Nachricht |  |  |  |
| 9078 | Dialog abgebrochen –<br>FinTS-Produkt ist nicht<br>registriert | Dialoginitialisierungsnachricht |  | Das verwendete<br>FinTS-Produkt ist<br>nicht registriert und<br>darf nicht mehr verwendet werden |  |
| 9110 | Unbekannter Aufbau | Nachricht<br>Auftragsliste<br>Auftrag |  | Ungültiger Aufbau der<br>Nachricht, der Auftragsliste oder des<br>Auftrags |  |
| 9120 | Nicht erwartet | Nachricht<br>Auftragsliste<br>Auftrag |  |  | Zwei Initialisierungen<br>nacheinander oder<br>Auftragsnachricht<br>ohne Initialisierung |
| 9120 | Kompressionsverfahren<br>wird nicht unterstützt | Nachricht<br>Auftragsliste |  |  |  |
| 9130 | Inhalt syntaktisch ungültig | Element |  | unerlaubte Zeichen<br>oder falsches Format | Betrag ungültig<br>Datum ungültig |
| 9140 | Inhalt zu lang | Element |  | Länge des Elements<br>entspricht nicht den<br>Formatvorgaben | IBAN hat zu viele<br>Stellen |
| 9145 | Inhalt zu kurz | Element |  | Länge des Elements<br>entspricht nicht den<br>Formatvorgaben | IBAN hat zu wenige<br>Stellen |
| 9150 | Belegung nicht erlaubt | Element |  |  | Ausführungsdatum<br>bei Einzelüberweisung belegt |
| 9160 | Fehlt | alle |  | Bezugs-DE wird nicht<br>belegt, da nicht definiert | Signatur fehlt<br>DE mit Status „Muss“<br>fehlt |
| 9170 | Tritt zu oft auf | alle |  |  | Zu viele Signaturen<br>Zu viele Verwendungszweckzeilen |
| 9180 | Wird nicht mehr akzeptiert | Auftrag<br>Element |  |  | Auftragsversion ist<br>veraltet. Bitte Kundenprodukt aktualisieren<br>Öffentlicher Schlüssel<br>des Kreditinstituts ist<br>nicht mehr aktuell |
| 9185 | HBCI-/FinTS-Version %1<br>wird nicht unterstützt | Nachricht | HBCI-Version<br>(opt.) |  | HBCI-/FinTS-Version<br>ist veraltet. Bitte Kundenprodukt aktualisieren |
| 9190 | Nachricht enthält kein erkennbares Sicherheitsmerkmal (Signatur) | Nachricht<br>Auftragsliste |  |  |  |

## [Seite 21](FinTS_Rueckmeldungscodes.pdf#page=21)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Fehlermeldungen | Stand:<br>03.02.2026 | Seite:<br>19 |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 9190 | Nachricht mit Sicherheitsmerkmal (Signatur) nicht<br>erwartet | Nachricht<br>Auftragsliste |  |  |  |
| 9210 | Inhaltlich ungültig | Element |  | Syntax ok, aber Belegung falsch | Mindestzeitraum bis<br>zum Ausführungstermin überschritten<br>Datum ist kein Buchungstag<br>unerlaubter Textschlüssel |
| 9210 | Auftrag abgelehnt-Auftragsdaten inkonsistent.<br>Eingereichter Auftrag gelöscht | Auftrag |  |  |  |
| 9210 | Auftrag abgelehnt-Zwei-Schritt-TAN inkonsistent.<br>Eingereichter Auftrag gelöscht | Auftrag |  |  |  |
| 9210 | Auftrag abgelehnt-kein<br>eingereichter Auftrag gefunden | Auftrag |  |  |  |
| 9210 | Auftrag abgelehnt-Auftragsreferenz ist unbekannt | Auftrag |  |  |  |
| 9210 | Auftrag abgelehnt-Kompetenz nicht ausreichend | Auftrag |  |  |  |
| 9210 | Gewählte Signaturmethode nicht zulässig | Nachricht<br>Auftragsliste |  |  |  |
| 9210 | Neue PIN zu einfach, enthält ungültige Zeichen<br>oder wurde bereits verwendet | Nachricht<br>Auftragsliste |  |  |  |
| 9210 | PIN/TAN - Brief bereits<br>angefordert | Nachricht<br>Auftragsliste |  |  |  |
| 9210 | Unbekanntes Kreditinstitut | Element |  |  |  |
| 9210 | Kundensystem-ID ungültig | Element |  |  |  |
| 9210 | Änderung des neu eingereichten Dauerauftrages<br>erst am Folgetag möglich | Auftrag |  |  |  |
| 9210 | RSA-Schlüsselerzeugung<br>- Schlüssel bereits vorhanden | Nachricht<br>Auftragsliste |  |  |  |
| 9210 | RSA-Schlüsselerzeugung<br>- Code des Sicherheitsverfahrens ungültig | Nachricht<br>Auftragsliste |  |  |  |
| 9210 | RSA-Schlüsselerzeugung<br>- Version des Sicherheitsverfahrens ungültig | Nachricht<br>Auftragsliste |  |  |  |
| 9210 | PIN/TAN-System gestört | Nachricht<br>Auftragsliste |  |  |  |
| 9210 | Auftragsart für PIN/TAN-Verfahren nicht unterstützt | Auftrag |  |  |  |

## [Seite 22](FinTS_Rueckmeldungscodes.pdf#page=22)

| Kapitel:<br>B | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>20 | Stand:<br>03.02.2026 | Kapitel: Code-Bedeutungen<br>Abschnitt: Fehlermeldungen |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 9210 | Betrag zu groß für Instant<br>Payment Zahlung | Auftrag |  |  |  |
| 9211 | Verwendung eines Secoders verpflichtend | Nachricht<br>Auftragsliste |  |  |  |
| 9212 | Inhalt zu groß | Element | Erlaubter<br>Maximalwert | Numerisches Feld mit<br>zu hohem Wert belegt | Betrag zu groß bei<br>Euroüberweisung<br>Betrag kann technisch<br>nicht verarbeitet werden |
| 9215 | Inhalt zu klein | Element | Erlaubter<br>Minimalwert | Numerisches Feld mit<br>zu kleinem Wert belegt | 0 als Überweisungsbetrag nicht erlaubt |
| 9219 | Schlüsselart falsch. | Nachricht<br>Auftragsliste |  |  |  |
| 9220 | Einzelposition %1 inhaltlich ungültig | Auftrag | Identifikationsnr. |  | Sammelauftrag abgelehnt, da fehlerhafter<br>Einzelauftrag Nr. %1 |
| 9220 | Schlüsselsperre nicht<br>möglich - formaler Fehler | Nachricht<br>Auftragsliste |  |  |  |
| 9220 | Terminierte Schlüsselsperre nicht zulässig | Nachricht<br>Auftragsliste |  |  |  |
| 9230 | Unzureichendes Guthaben des Kontos | Auftrag |  |  |  |
| 9250 | Namensabgleich nicht<br>möglich. Bitte später erneut oder über Opt-Out<br>einreichen | Auftrag |  | Wenn ein VOP-Prüfergebnis über einen längeren Zeitraum (z.B. bei sehr<br>großen Sammlern)<br>nicht abschließend<br>erstellt werden kann,<br>kann dies hiermit mitgeteilt werden. Der<br>Sammler soll ggf.<br>später oder über<br>HKVOO eingereicht<br>werden. |  |
| 9255 | Echtzeitlimit überschritten | Auftrag | ggf. Internet-Link | Im Falle der Überschreitung des Echtzeitlimits kann dem<br>Kunden vom Kundenprodukt eine Anpassung des Limits über<br>HKELA, (falls unterstützt) oder über eine<br>Weiterleitung in das<br>Internetbanking angeboten werden. |  |
| 9310 | Elektronische Signatur<br>noch nicht hinterlegt | Nachricht<br>Auftragsliste |  | Benutzer registriert,<br>aber öffentlicher<br>Schlüssel noch nicht<br>an das Kreditinstitut<br>geschickt. |  |
| 9311 | PIN/TAN-System nicht<br>verfügbar | Nachricht |  |  |  |
| 9315 | &lt;Code intern genutzt&gt; |  |  | Institutsspezifische<br>Belegung |  |

## [Seite 23](FinTS_Rueckmeldungscodes.pdf#page=23)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Fehlermeldungen | Stand:<br>03.02.2026 | Seite:<br>21 |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 9320 | Elektronische Signatur<br>noch nicht freigeschaltet | Nachricht<br>Auftragsliste |  | Öffentlicher Schlüssel<br>bereits an das Kreditinstitut geschickt, "Ini-Brief" jedoch noch<br>nicht, oder das Kreditinstitut hat nach Erhalt des "Ini-Briefs"<br>die Signatur noch<br>nicht freigegeben. |  |
| 9330 | Elektronische Signatur<br>gesperrt | Nachricht<br>Auftragsliste |  | Gesamtsperrung |  |
| 9330 | TAN-Generator gesperrt.<br>Führen Sie ggf. eine<br>TAN-Gen.-<br>Synchronisation durch | Nachricht<br>Auftragsliste |  |  |  |
| 9330 | Schlüsseleigner gesperrt | Nachricht<br>Auftragsliste |  |  |  |
| 9330 | Schlüssel gesperrt | Nachricht<br>Auftragsliste |  |  |  |
| 9331 | Synchronisieren des<br>neuen TAN-Mediums<br>nicht möglich | Nachricht<br>Auftragsliste |  | Die initiale explizite<br>Synchronisierung<br>schlägt fehl |  |
| 9333 | PIN-Zugang (noch) nicht<br>freigeschaltet | Nachricht<br>Auftragsliste |  |  |  |
| 9340 | Elektronische Signatur<br>falsch | Nachricht<br>Auftragsliste |  |  |  |
| 9340 | Signatur fehlerhaft | Nachricht<br>Auftragsliste |  |  |  |
| 9340 | Sicherheitsprofil unbekannt | Nachricht<br>Auftragsliste |  |  |  |
| 9350 | Zertifikat abgelaufen | Nachricht<br>Auftragsliste |  |  |  |
| 9350 | Sperrung des Schlüssels<br>nach weiteren %1<br>Falschsignaturen | Nachricht<br>Auftragsliste | Anzahl |  |  |
| 9351 | Zertifikat gesperrt | Nachricht<br>Auftragsliste |  |  |  |
| 9352 | Zertifikatseigner unbekannt | Nachricht<br>Auftragsliste |  |  |  |
| 9353 | Zertifikatssignatur falsch | Nachricht<br>Auftragsliste |  |  |  |
| 9354 | Bitte Einreichung der<br>Zweitkennung wiederholen mit RDHx | Nachricht<br>Auftragsliste |  |  |  |
| 9355 | Fehler im Zertifikatsaufbau | Element |  |  |  |

## [Seite 24](FinTS_Rueckmeldungscodes.pdf#page=24)

| Kapitel:<br>B | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>22 | Stand:<br>03.02.2026 | Kapitel: Code-Bedeutungen<br>Abschnitt: Fehlermeldungen |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 9356 | Zertifikatstyp nicht akzeptiert | Element |  |  |  |
| 9357 | Zertifikat erwartet | Nachricht |  |  | Die Nachricht enthält<br>kein Zertifikat, obwohl<br>verpflichtend |
| 9359 | OCSP-Anfrage nicht beendet | Nachricht<br>Auftragsliste |  |  |  |
| 9360 | Sperrung der Signatur<br>nach weiteren %1<br>Falschsignaturen | Nachricht<br>Auftragsliste | Anzahl |  |  |
| 9360 | Sperrung der TAN-Liste<br>nach weiteren %1 Fehlversuchen | Nachricht<br>Auftragsliste | Anzahl |  |  |
| 9360 | Schlüssel wurde gesperrt | Nachricht<br>Auftragsliste |  |  |  |
| 9361 | Dialog abgebrochen - Sicherheitsverfahren nicht<br>mehr zulässig | Dialoginitialisierungsnachricht |  | Das verwendete Sicherheitsverfahren<br>ist nicht mehr zulässig |  |
| 9370 | Signaturberechtigung<br>reicht nicht aus | Auftrag |  | Zwei "B-Unterschriften" für "Und-Konten", die mindestens<br>eine "A-Unterschrift"<br>erfordern | Anzahl Signaturen<br>nicht ausreichend |
| 9380 | Benutzer hat keine Auftragsberechtigung | Auftrag |  | Signatur der Initialisierung reicht nicht<br>zum Versenden des<br>Auftrages aus |  |
| 9380 | Gewähltes Zwei-Schritt-TAN-Verfahren nicht zulässig | Nachricht<br>Auftragsliste |  |  |  |
| 9380 | Gewähltes DK-Signatur-Verfahren nicht zulässig | Nachricht<br>Auftragsliste |  |  |  |
| 9380 | Administrator hat keine<br>Berechtigung für Institut | Nachricht | Institut |  |  |
| 9380 | Signatur Herausgeber<br>falsch - Nachricht abgelehnt | Nachricht<br>Auftragsliste |  |  |  |
| 9380 | Benutzer hat keine Auftragsberechtigung | Auftrag |  |  |  |
| 9390 | Doppeleinreichung | Auftrag |  |  |  |
| 9391 | Neue Kundensystem-ID<br>holen | Dialoginitialisierungsnachricht |  |  |  |
| 9400 | Allgemeiner Fehler des<br>Sicherheitsmediums | Nachricht<br>Auftragsliste |  |  | Sicherheitsmedium<br>unbekannt<br>Sicherheitsmedium<br>ungültig |
| 9420 | Challenge-Betrag passt<br>nicht zum Auftrag | Element |  |  |  |
| 9800 | Abgebrochen | Dialog |  | Kreditinstitutsseitige<br>Beendigung des Dialoges |  |

## [Seite 25](FinTS_Rueckmeldungscodes.pdf#page=25)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Fehlermeldungen | Stand:<br>03.02.2026 | Seite:<br>23 |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 9901 | Fehler Kryptomodul Signaturverifizierung | Nachricht<br>Auftragsliste |  |  |  |
| 9910 | PIN ungültig, bitte richtige<br>PIN eingeben | Nachricht<br>Auftragsliste |  |  |  |
| 9910 | Ihre PIN ist gesperrt. Mit<br>korrekter PIN und TAN<br>können Sie die Sperre<br>aufheben | Nachricht<br>Auftragsliste |  |  |  |
| 9910 | TAN-Reihe gesperrt. Bitte<br>wenden Sie sich an Ihr<br>kontoführendes Institut | Nachricht<br>Auftragsliste |  |  |  |
| 9910 | Chipkarte gesperrt, kein<br>chipTAN mehr möglich | Nachricht<br>Auftragsliste |  |  |  |
| 9920 | Reservierung nicht möglich, keine freien TANs<br>mehr vorhanden | Nachricht<br>Auftragsliste |  |  |  |
| 9930 | Ihre PIN ist gesperrt. | Nachricht<br>Auftragsliste |  |  |  |
| 9931 | Sperrung des Kontos<br>nach %1 Fehlversuchen | Nachricht<br>Auftragsliste | Anzahl |  |  |
| 9931 | Teilnehmersperre durchgeführt | Nachricht<br>Auftrag |  |  |  |
| 9931 | Teilnehmersperre durchgeführt, Entsperren nur<br>durch Kreditinstitut | Nachricht<br>Auftrag |  |  |  |
| 9939 | Freischalten der Mobilfunknummer für mobileTAN nicht möglich | Nachricht<br>Auftragsliste |  |  |  |
| 9941 | TAN ungültig | Element |  |  |  |
| 9941 | Signatur ungültig | Element |  |  |  |
| 9942 | PIN ungültig | Element |  |  |  |
| 9942 | neue PIN ungültig | Element |  |  |  |
| 9942 | Neue PIN zu kurz | Element |  |  |  |
| 9942 | Neue PIN zu lang | Element |  |  |  |
| 9943 | TAN bereits verbraucht | Element |  |  |  |
| 9951 | Zeitüberschreitung im<br>Zwei-Schritt-Verfahren-TAN ungültig | Nachricht<br>Auftragsliste |  |  |  |
| 9951 | Zeitüberschreitung im<br>Zwei-Schritt-Verfahren-Signatur ungültig | Nachricht<br>Auftragsliste |  |  |  |
| 9953 | Nur ein TAN-pflichtiger<br>Auftrag pro Nachricht erlaubt | Nachricht<br>Auftragsliste |  |  |  |
| 9953 | Nur ein Signatur-pflichtiger Auftrag pro Nachricht<br>erlaubt | Nachricht<br>Auftragsliste |  |  |  |
| 9954 | Mehrfach-TANs nicht erlaubt | Nachricht<br>Auftragsliste |  |  |  |

## [Seite 26](FinTS_Rueckmeldungscodes.pdf#page=26)

| Kapitel:<br>B | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>24 | Stand:<br>03.02.2026 | Kapitel: Code-Bedeutungen<br>Abschnitt: Fehlermeldungen |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 9954 | Mehrfach-Signaturen<br>nicht erlaubt | Nachricht<br>Auftragsliste |  |  |  |
| 9955 | Ein-Schritt-TAN-Verfahren nicht zugelassen | Nachricht<br>Auftragsliste |  |  |  |
| 9956 | Zeitversetzte Eingabe<br>von Mehrfach-TANs nicht<br>erlaubt | Nachricht<br>Auftragsliste |  |  |  |
| 9956 | Zeitversetzte Eingabe<br>von Mehrfach-Signaturen<br>nicht erlaubt | Nachricht<br>Auftragsliste |  |  |  |
| 9957 | Wechsel des Signatur-Prozesses bei Mehrfach-Signaturen nicht erlaubt | Nachricht<br>Auftragsliste |  |  |  |
| 9957 | Wechsel des TAN-Prozesses bei Mehrfach-TANs nicht erlaubt | Nachricht<br>Auftragsliste |  |  |  |
| 9958 | Das genutzte Legitimationsverfahren wird nicht<br>mehr unterstützt | Nachricht<br>Auftragsliste |  |  |  |
| 9959 | SMS konnte nicht gesendet werden – bitte Vorgang wiederholen | Nachricht<br>Auftragsliste |  |  |  |
| 9960 | Es kann kein TAN-pflichtiger Auftrag durchgeführt werden. | Nachricht<br>Auftragsliste |  |  |  |
| 9961 | Bitte schalten Sie die Mobilfunkverbindung für mobileTAN frei | Nachricht<br>Auftragsliste |  | Die Freischaltung mittels HKMTF ist erforderlich. |  |
| 9962 | Auftrag nicht ausgeführt –<br>die Telefonbezeichnung<br>ist unbekannt | Nachricht<br>Auftragsliste |  |  |  |
| 9963 | Auftrag nicht ausgeführt –<br>Rufnummer für SMS fehlerhaft | Nachricht<br>Auftragsliste |  |  |  |
| 9964 | Auftrag nicht ausgeführt –<br>keine gültige Karte für<br>chipTAN | Nachricht<br>Auftragsliste |  |  |  |
| 9980 | Abgebrochen-Zweischrittdialog | Dialog |  |  |  |
| 9980 | Änderung des TAN-Verfahrens über Internet-banking erforderlich | Nachricht<br>Auftragsliste |  |  |  |
| 9991 | chipTAN nicht zulässig<br>bei Benutzerkennung für<br>TANalt | Nachricht<br>Auftragsliste |  |  |  |
| 9992 | Eine neue TAN-Liste<br>wurde bereits erstellt | Nachricht<br>Auftragsliste |  |  |  |
| 9997 | Zurzeit Wartungsarbeiten | Dialog |  |  |  |
| 9998 | Daten sind nicht zu entschlüsseln. | Nachricht<br>Auftragsliste |  |  |  |
| 9998 | Kein Auszug für Konto<br>möglich, da keine Auszugserstellung | Auftrag |  |  |  |

## [Seite 27](FinTS_Rueckmeldungscodes.pdf#page=27)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>B |
| --- | --- | --- |
| Kapitel: Code-Bedeutungen<br>Abschnitt: Fehlermeldungen | Stand:<br>03.02.2026 | Seite:<br>25 |

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 9999 | Auftrag konnte aus technischen Gründen nicht<br>verarbeitet werden. | Auftrag |  |  |  |

## [Seite 28](FinTS_Rueckmeldungscodes.pdf#page=28)

| Kapitel:<br>C | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>26 | Stand:<br>03.02.2026 | Kapitel: Prozessbeispiele<br>Abschnitt: Wechsel des Schlüssels bzw. Sicherheitsprofils des Benutzers |

### C. PROZESSBEISPIELE

Dieser Abschnitt enthält exemplarische Prozesse zur Verwendung spezieller Rückmeldungscodes, die das Verständnis für die Zusammenhänge erleichtern sollen. Es
ist nicht davon auszugehen, dass die Prozesse bei jedem Kreditinstitut in exakt der
gleichen Weise implementiert sind. Jedoch sind die grundsätzlichen Verhaltensweisen bei der Verwendung spezifischer Rückmeldungscodes ähnlich.

### C.1 Wechsel des Schlüssels bzw. Sicherheitsprofils des Benutzers

### C.1.1 RM=3340 „Karte erneuern. Benutzerschlüssel noch gültig bis %1“

Mit dem Rückmeldungscode 3340 kann das Kreditinstitut dem Kundensystem signalisieren, dass es die RDH-x-Benutzerschlüssel neu generieren soll. Dies kann z. B.
bei einer Aufhebung der Einschränkungen bezüglich der maximalen Schlüssellängen
des Sicherheitsprofils (s. [HBCI], Kap. B.1.1) erforderlich sein. Die neu generierten
öffentlichen RDH-x-Schlüssel des Kunden müssen anschließend mit dem Geschäftsvorfall "Änderung eines öffentlichen Schlüssels des Kunden einreichen" (s. [HBCI],
Kap. B.6.2.1) an das Kreditinstitut übermittelt werden.

### C.1.2 RM=3345 „Profilwechsel Chipkarte (RDHx) durchführen bis %1“

Mit dem Rückmeldungscode 3345 kann das Kreditinstitut dem Kundensystem signalisieren, dass es einen Sicherheitsprofilwechsel von RDH-x auf RDH-y durchführen
soll. Dazu muss das Kundensystem ein neues RDH-x-Sicherheitsmedium erzeugen
und die RDH-x-Benutzerschlüssel neu generieren. Die neu generierten öffentlichen
RDH-x-Schlüssel des Benutzers müssen anschließend mit dem Geschäftsvorfall "Änderung eines öffentlichen Schlüssels des Kunden einreichen" (s. [HBCI], Kap.
B.6.2.1) an das Kreditinstitut übermittelt werden.

### C.2 TANalt Selbst- und Zwangsumstellung

Das folgende Szenario tritt bei der Umstellung eines TAN-Listen-Verfahrens wie z. B.
iTAN auf die neuen, kontext-basierten DK-Verfahren chipTAN1 (bzw. Sm@rtTAN-plus
oder Sm@rtTAN-optic) und mobileTAN (bzw. smsTAN) auf. Als Beispiel dient der
Prozess wie er in der Sparkassen-Finanzgruppe von beinahe allen Instituten angeboten wird. Dabei wird davon ausgegangen, dass zumindest bei einigen Kundengruppen die Umstellung selbstständig, d. h. ohne Mitwirkung des Kreditinstituts erfolgen
soll. Hierfür sollen automatisierte Prozesse vorgesehen werden, die über entsprechende Rückmeldungscodes angestoßen werden.

Grundsätzlich ist die Umstellung auf die neuen Sicherungsverfahren auch über
FinTS-Geschäftsvorfälle wie z. B. HKMTR, HKMTF, HKTAB, HKTAU möglich. Da die
Umstellungsprozesse selbst jedoch sehr institutsspezifisch sind, spielen FinTS Kundenprodukte dabei eine untergeordnete Rolle – die Prozesse laufen gängigerweise
in den Internet-Banking Applikationen des Instituts ab. Trotzdem muss ein FinTS-Kundenprodukt in geeigneter Weise auf bestimmte Rückmeldungscodes reagieren,
um sicherzustellen, dass z. B. je nach Umstellungsstatus nur die dafür zugelassenen
Geschäftsvorfälle ausgeführt werden dürfen. Auch können dem Kunden auf Basis der

1 Im Folgenden werden die DK-Begriffe chipTAN (manuell / optisch) und mobileTAN verwendet.

## [Seite 29](FinTS_Rueckmeldungscodes.pdf#page=29)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>C |
| --- | --- | --- |
| Kapitel: Prozessbeispiele<br>Abschnitt: TANalt Selbst- und Zwangsumstellung | Stand:<br>03.02.2026 | Seite:<br>27 |

Rückmeldungsparameter detaillierte Informationen über den Umstellungsstatus mitgeteilt werden. Somit greifen die Prozesse in der Internet-Banking-Applikation und im
FinTS-Kundenprodukt ineinander, um dem Kunden ein konsistentes Gesamtbild zu
vermitteln. Dies ist speziell für Kunden wichtig, die normalerweise ihre Bankgeschäfte
mit dem FinTS-Kundenprodukt erledigen und somit auf geschaltete Kampagnen in
der Internet-Banking-Applikation nicht aufmerksam würden.

In der folgenden Darstellung werden die Prozesse im FinTS-Kundenprodukt inklusive
möglicher Schnittstellen zur Internet-Banking-Applikation dargestellt. Das Verhalten
des Internet-Banking selbst ist aufgrund der unterschiedlichen Ausprägungen nicht
Inhalt dieser Betrachtung.

Im Zusammenhang mit der Umstellung der Sicherheitsverfahren werden folgende
Rückmeldungscodes inklusive diverser Rückmeldungsparameter verwendet:

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 3950 | Änderung auf ein anderes TAN-Verfahren ist im<br>Internet-Banking möglich | Segment | P1 bis P9:<br>Sicherheitsfunktion | Je nach Verfahren<br>Auswahl eines Registrierungs-GV. |  |
| 3951 | Änderung auf ein anderes TAN-Verfahren ist im<br>Internet-Banking erforderlich | Segment | P1 bis P9:<br>Sicherheitsfunktion | Je nach Verfahren<br>Auswahl eines Registrierungs-GV. |  |
| 3952 | Erfolgreicher Prozessschritt bei der Selbstumstellung | Segment | P1 bis P9 | Mitteilungen über<br>Umstellungsprozess |  |

Beim Umstellungsprozess wird von zwei unterschiedlichen Migrationsstufen ausgegangen:

♦ Selbstumstellung

In diesem Stadium wird der Kunde darauf hingewiesen, dass die Möglichkeit besteht,
auf andere Sicherungsverfahren umzustellen. Dies wird durch den FinTS-Rückmeldungscode 3950 „Änderung auf ein anderes TAN-Verfahren ist im Internet-Banking möglich“ signalisiert. Auf welche anderen Verfahren der Kunde
wechseln kann, wird ihm in den Rückmeldungsparametern mitgeteilt.

♦ Zwangsumstellung

In diesem Zustand kann der Kunden zunächst keine Geschäftsvorfälle außer den zur
Umstellung benötigten mehr ausführen. Dies wird durch den FinTS-Rückmeldungscode 3951 „Änderung auf ein anderes TAN-Verfahren ist im Internet-Banking erforderlich“ signalisiert. Der Kunde muss nun eines der angebotenen
Verfahren für den Wechsel auswählen. Einzelheiten dazu werden ihm in den Rückmeldungsparametern mitgeteilt.

Im Folgenden werden die drei Rückmeldungscodes und die speziellen Reaktionsvorschriften detailliert dargestellt.

### C.2.1 RM=3950 "Änderung auf ein anderes TAN-Verfahren ist im Internet-Banking möglich"

Dieser Rückmeldungscode wird zusammen mit dem RM-Code 3952 im Rahmen der
Selbstumstellung verwendet.

## [Seite 30](FinTS_Rueckmeldungscodes.pdf#page=30)

| Kapitel:<br>C | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>28 | Stand:<br>03.02.2026 | Kapitel: Prozessbeispiele<br>Abschnitt: TANalt Selbst- und Zwangsumstellung |

♦ Übergebene Rückmeldungsparameter:

| Parameter | Bedeutung | Inhalt |
| --- | --- | --- |
| P1 | Zielverfahren (Sicherheitsfunktion, kodiert) | z. B. {chipTAN optisch}, {chipTAN manuell} oder {mobileTAN} bzw. Kombinationen davon. |

Zahlenbeispiel für das Zielverfahren: {910:911 , 920 , 910:911:920}

♦ Reaktion des FinTS-Kundenproduktes

Außer der Anzeige des Rückmeldungstextes ist keine Aktion erforderlich. Optional
kann darauf hingewiesen werden, dass die Umstellung des Sicherungsverfahrens in
der Internet-Banking-Applikation möglich ist, z. B.

Sie können Ihr TANalt-Verfahren über unser Internet-Banking auf ein neues Sicherungsverfahren umstellen.

### C.2.2 RM=3951 " Änderung auf ein anderes TAN-Verfahren ist im Internet-Banking erforderlich"

Dieser Rückmeldungscode wird zusammen mit dem RM-Code 3952 im Rahmen der
Selbstumstellung verwendet.

♦ Übergebene Rückmeldungsparameter:

| Parameter | Bedeutung | Inhalt |
| --- | --- | --- |
| P1 | Zielverfahren (Sicherheitsfunktion, kodiert) | z. B. {chipTAN optisch}, {chipTAN manuell} oder {mobileTAN} bzw. Kombinationen davon. |

Zahlenbeispiel für das Zielverfahren: {910:911 , 920 , 910:911:920}

♦ Reaktion des FinTS-Kundenproduktes

Außer der verpflichtenden Anzeige des Rückmeldungstextes ist keine Aktion erforderlich. Optional kann darauf hingewiesen werden, dass die Umstellung des Sicherungsverfahrens in der Internet-Banking-Applikation möglich ist, z. B.

Sie müssen Ihr TANalt-Verfahren über unser Internet-Banking auf ein neues Sicherungsverfahren umstellen.

Zusätzlich müssen die ausführbaren Geschäftsvorfälle über den in der UPD definierten Umfang hinaus eingeschränkt werden. Die Details hierzu werden mit dem Rückmeldungscode 3952 übermittelt.

### C.2.3 RM=3952 "Erfolgreicher Prozessschritt bei der Selbstumstellung"

Dieser Rückmeldungscode wird zusammen mit dem RM-Code=3950 / 3951 im Rahmen der Selbstumstellung verwendet.

♦ Übergebene Rückmeldungsparameter:

| Parameter | Bedeutung | Inhalt |
| --- | --- | --- |
| P1 | Umstellungsfortschritt | z. B. {0, 1, 2, 3, 11} |
| P2 | Vertragsstatus | z. B. {1, 9} |
| P3 | Datum TANalt-Abkündigung | z. B. 31.12.2011 |

Hierbei haben die einzelnen Parameter folgende Bedeutung:

## [Seite 31](FinTS_Rueckmeldungscodes.pdf#page=31)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>C |
| --- | --- | --- |
| Kapitel: Prozessbeispiele<br>Abschnitt: TANalt Selbst- und Zwangsumstellung | Stand:<br>03.02.2026 | Seite:<br>29 |

### Umstellungsfortschritt

| P1 | Bedeutung |
| --- | --- |
| 0 | Bitte beginnen Sie mit der Änderung des TAN-Verfahrens |
| 1 | Mobilfunkverbindung wurde erfolgreich für mobileTAN erfasst |
| 2 | Bitte geben Sie den Registrierungscode aus dem Brief ein |
| 3 | Bitte geben Sie den Freischaltcode aus der SMS ein |
| 11 | Bitte schließen Sie die chipTAN-Umstellung ab |

### Vertragsstatus

| P2 | Bedeutung |
| --- | --- |
| 0 | Bitte beginnen Sie mit der Änderung des TAN-Verfahrens |
| 0 | Kunde befindet sich in der Selbstumstellung, ist aber für eine zukünftige Zwangsumstellung selektiert |
| 1 | Kunde befindet sich in der Zwangsumstellung |
| 9 | Kunde hat die Zwangsumstellung nicht bis zum &lt;Datum TANalt-Abkündigung&gt; abgeschlossen |

♦ Reaktion des FinTS-Kundenproduktes

In Verbindung mit RM-Code=3950:
Unabhängig von der Belegung der Rückmeldungsparameter P1 bis P3 ist außer der
verpflichtenden Anzeige des Rückmeldungstextes keine weitere Aktion erforderlich.
Insbesondere sind weiterhin alle in der UPD definierten Geschäftsvorfälle zugelassen.

In Verbindung mit RM-Code=3951:
Sind die Rückmeldungsparameter P1 bis P3 für RM-Code=3952 belegt, müssen
darüber hinaus folgende Aktivitäten erfolgen:
(1) Optionale Anzeige des Datums der TANalt-Abkündigung
(2) Einschränkung der erlaubten Geschäftsvorfälle abhängig von P1 bis P3

### C.2.3.1 Optionale Anzeige des Datums der TANalt-Abkündigung

Ist P3 belegt, kann optional auf das TANalt-Abkündigungsdatum hingewiesen werden, z. B.

Das TANalt-Verfahren steht Ihnen nur noch bis &lt;Datum der
TANalt-Abkündigung&gt; zur Verfügung.

### C.2.3.2 Handlungsanweisung zur Einschränkung der ausführbaren Geschäftsvorfälle

Im Rahmen der Verpflichtung zur Umstellung auf ein neues Sicherungsverfahren
müssen bei RM-Code=3951 und Belegung der Parameter P1 bis P3 drei Zustände
unterschieden werden, in denen unterschiedliche Arten von Geschäftsvorfällen ausgeführt werden dürfen:

♦ Zeitraum A: Kunde hat noch kein neues Verfahren gewählt

Kennzeichen für diesen Zustand:

P1 &lt;Umstellungsfortschritt&gt; = 0

P2 &lt;Vertragsstatus&gt; = beliebig

## [Seite 32](FinTS_Rueckmeldungscodes.pdf#page=32)

| Kapitel:<br>C | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>30 | Stand:<br>03.02.2026 | Kapitel: Prozessbeispiele<br>Abschnitt: Optimierung des Kartentauschs bei chipTAN |

P3 &lt;Datum TANalt-Abkündigung&gt; = beliebig

Mit Ausnahme der Geschäftsvorfälle zur Aufhebung von Zwangszuständen sind in
Zeitraum A keine TAN-pflichtigen GVs per TANalt zugelassen.

Außer der Dialoginitialisierung sind somit nur folgende Geschäftsvorfälle erlaubt:

HKPAE / DKPAE:
PIN ändern

HKPSA / DKPSA:
PIN-Sperre aufheben

HKPSP / DKPSP:
PIN-Sperre

♦ Zeitraum B: Kunde hat ein neues Verfahren gewählt, ist aber noch nicht freige-

schaltet
Kennzeichen für diesen Zustand:

P1 &lt;Umstellungsfortschritt&gt; = ungleich 0

P2 &lt;Vertragsstatus&gt; = 1

P3 &lt;Datum TANalt-Abkündigung&gt; = noch nicht erreicht

Im Zeitraum B sind wieder alle in der UPD zugelassenen TAN-pflichtigen Geschäftsvorfälle mit dem TANalt-Verfahren erlaubt. Zeitraum B gilt bis das &lt;Datum TANalt-Abkündigung&gt; erreicht ist.

♦ Zeitraum C: Kunde möchte TANalt nach dem &lt;TANalt-Abschaltdatum&gt; verwen-

den
Kennzeichen für diesen Zustand:

P1 &lt;Umstellungsfortschritt&gt; = ungleich 0

P2 &lt;Vertragsstatus&gt; = 9

P3 &lt;Datum TANalt-Abkündigung&gt; ist erreicht

Im Zeitraum C sind wie in Zeitraum A mit Ausnahme der Geschäftsvorfälle zur Aufhebung von Zwangszuständen keine TAN-pflichtigen GVs per TANalt zugelassen.

Außer der Dialoginitialisierung sind somit nur folgende Geschäftsvorfälle erlaubt:

HKPAE / DKPAE:
PIN ändern

HKPSA / DKPSA:
PIN-Sperre aufheben

HKPSP / DKPSP:
PIN-Sperre

### C.3 Optimierung des Kartentauschs bei chipTAN

Die folgenden beiden Prozesse dienen der Verbesserung der Benutzerfreundlichkeit
im Zusammenhang mit dem turnusmäßigen Tausch von Chipkarten im chipTAN-Verfahren. Das Problem dabei besteht darin, dass der Versand der Folgekarten i. A.
selbstständig durch die Verlage erfolgt und im Online-Banking-System der Institute
nicht bekannt ist, wann exakt der Kunde im Besitz der Karte ist.

Die folgenden beiden Prozessoptimierungen sollen den Kunden beim Kartenwechsel
unterstützen.

## [Seite 33](FinTS_Rueckmeldungscodes.pdf#page=33)

| Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes | Version:<br>3.0 / 4.x FV | Kapitel:<br>C |
| --- | --- | --- |
| Kapitel: Prozessbeispiele<br>Abschnitt: Entsperren der PIN bei mobile-TAN | Stand:<br>03.02.2026 | Seite:<br>31 |

### C.3.1 Erinnerung im Rahmen der Dialoginitialisierung

Im Rahmen der Dialoginitialisierungsantwort wird der folgende neue Rückmeldungsparameter ausgegeben:

| Code | Code-Bedeutung | Bezug | Parameter | Anmerkungen | Beispiel |
| --- | --- | --- | --- | --- | --- |
| 3944 | Bitte benutzen Sie die erhaltene Folgekarte %1<br>zur TAN-Erzeugung | Segment | Kartennummer (opt.) |  |  |

Die Meldung wird ausgegeben, wenn der Kunde eine Folgekarte erhalten hat (erfolgt
üblicherweise im 3. Quartal), diese aber nach dem 01.12. immer noch nicht für chip-TAN einsetzt. Die Meldung soll den Kunden dann dazu animieren, die TAN mit der
neuen Karte zu generieren. Bei manchen Instituten wird die Nummer der Folgekarte
automatisch in den Stammdaten hinterlegt, eine manuelle Zuordnung der neuen
Karte ist dort nicht mehr notwendig.

### C.3.2 Anzeige der Kartennummer bei der Challenge-Anforderung)

Bei einigen Instituten wird beim Geschäftsvorfall HITAN (ab Segmentversion #3) im
Datenelement „Bezeichnung des TAN-Mediums“ die Nummer der zu verwendenden
Karte übermittelt. Die Übermittlung des Parameters erfolgt im Format „Kartennummer xyyzzzzzzz“.

Diese Nummer sollte Kundenproduktseitig dargestellt werden, um dem Kunden die
Verwendung der korrekten Karte zu erleichtern, z. B.:

Zur Bestätigung des Auftrags bitte die im TAN-Generator
angezeigte
TAN
eingeben
und
absenden
(Kartennummer
xyyzzzzzzz).

### C.4 Entsperren der PIN bei mobile-TAN

Die Rückmeldungscodes 3940 und 3941 zur Übertragung der Mobilfunkverbindung
werden von Kreditinstituten auch bei der Entsperrung der PIN verwendet.

### C.5 Verpflichtende Verwendung eines Secoders

Zur Erhöhung der Sicherheit kann ein Kreditinstitut beim Einsatz des Sicherheitsverfahrens HBCI die Verwendung eines Secoders nach Sicherheitsfunktion = 811 zwingend fordern, wenn dies mit dem Kunden entsprechend vereinbart wurde.

Voraussetzung
hierfür
ist,
dass
das
Kundenprodukt
im
Rahmen
der
(Dialog-)Initialisierung das Verfahren gemäß Sicherheitsfunktion = 811 ausgewählt
und eine zusätzliche Visualisierungsbestätigungssignatur mit Hilfe des Secoders erzeugt hat.

Das Kreditinstitut muss die Information, ob der Einsatz eines Secoders zwingend erforderlich ist in den Anwendungs-Stammdaten des Benutzers bzw. Kunden vorhalten,
um eine entsprechende Entscheidung treffen zu können.

Wird der Einsatz eines Secoders vorausgesetzt und versucht das Kundenprodukt
eine (Dialog-)Initialisierung mit einem anderen Sicherheitsverfahren durchzuführen,
so kann das Kreditinstitut den Dialog mit dem Rückmeldungscode 9211 beenden.

## [Seite 34](FinTS_Rueckmeldungscodes.pdf#page=34)

| Kapitel:<br>C | Version:<br>3.0 / 4.x FV | Financial Transaction Services (FinTS)<br>Dokument: Rückmeldungscodes |
| --- | --- | --- |
| Seite:<br>32 | Stand:<br>03.02.2026 | Kapitel: Prozessbeispiele<br>Abschnitt: Änderung von Anmeldedaten |

### C.6 Änderung von Anmeldedaten

In manchen Anwendungssituationen werden kreditinstitutsseitig die Anmeldedaten
eines Benutzers geändert oder erweitert. Ein konkretes Beispiel ist die Einführung
von Anmeldenamen anstatt von Benutzerkennung und Kunden-ID bei der Anmeldung
im Rahmen der (Dialog-)Initialisierung.

Für eine komfortable Migration auf die neuen Anmeldedaten kann ein Kreditinstitut im
Rahmen eines bestehenden personalisierten Dialogs direkt als Antwort auf die (Dialog-)Initialisierung – und nur dann – unter Verwendung des Rückmeldungscodes
3072 neue Anmeldedaten an das Kundenprodukt übermitteln.

Bei [FinTS-V4] wird in der Initialisierungsantwort ggf. nach Durchführung / Ablehnung
zusätzlich enthaltener Aufträge direkt das Endekennzeichen gesetzt und damit der
Dialog beendet.

Bei [FinTS-V3] muss das Kundenprodukt nach Erhalt des Rückmeldungscode 3072
selbst eine Dialogendenachricht senden, um seinerseits den Dialog zu beenden.

Anschließend muss das Kundenprodukt die neu erhaltenen Anmeldedaten in seine
Kundenverwaltung integrieren und diese ab dann verwenden.

Folgende Informationen können mit Hilfe des Rückmeldungscode 3072 und den zugehörigen Rückmeldungsparametern übermittelt werden:

P1: Benutzerkennung

P2: Kunden-ID

P3: Anmeldename

### C.7 RM-Code=9000 – Parameter P1 „Segmentkennung“

Bei Auftreten des Rückmeldungscode 9000 „Status indifferent“ soll bei Abbrüchen
wenn möglich der Parameter P1 mit der Segmentkennung z. B. eines Bestandsabrufs
(z. B. HKCAZ oder auch HKSAL …) belegt werden, die vom Kundenprodukt als
nächstes ausgeführt werden muss, um ggf. nähere Informationen zum Abbruch zu
erhalten.
