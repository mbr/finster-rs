# FinTS 3.0 Specification

These specification documents are published by Deutsche Kreditwirtschaft and are **not** covered by the license of this repository. They are redistributed here under the terms stated in the documents themselves (translated summary below).

## Documents

| File | Description |
|------|-------------|
| `FinTS_3.0_Master.pdf` | Overview and introduction ([source][master]) |
| `FinTS_3.0_Formals.pdf` | Wire format and basic protocol ([source][formals]) |
| `FinTS_Rueckmeldungscodes.pdf` | Response code directory ([source][rueck]) |
| `FinTS_3.0_Messages_Geschaeftsvorfaelle.pdf` | Business transaction messages ([source][msg-gv]) |
| `FinTS_3.0_Messages_VOP.pdf` | Verification of Payee messages ([source][msg-vop]) |
| `FinTS_4.1_Messages_Finanzdatenformate.pdf` | Financial data formats ([source][msg-fin]) |
| `FinTS_3.0_Echtzeitbenachrichtigungen.pdf` | Real-time notifications ([source][echtzeit]) |
| `FinTS_3.0_Security_HBCI.pdf` | HBCI cryptographic signatures ([source][sec-hbci]) |
| `FinTS_3.0_Security_PINTAN.pdf` | PIN/TAN authentication ([source][sec-pintan]) |
| `FinTS_3.0_Security_Secoder.pdf` | Alternative security procedures ([source][sec-secoder]) |

[master]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL2ZpbnRzdjMvRmluVFNfMy4wX01hc3Rlcl8yMDE4LTExLTI5LnBkZiIsInBhZ2UiOjEyN30.jIPC4y3qciPUEChfHfDD7xpD913MxGLQ2eJexp-ePAA/FinTS_3.0_Master_2018-11-29.pdf
[formals]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL2ZpbnRzdjMvRmluVFNfMy4wX0Zvcm1hbHNfMjAxNy0xMC0wNl9maW5hbF92ZXJzaW9uLnBkZiIsInBhZ2UiOjEyN30.MANXN-eeq29ce6Hc3d7owo72qf9ONKxkucjnaR1ESDM/FinTS_3.0_Formals_2017-10-06_final_version.pdf
[rueck]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL0ZpblRTX1J1ZWNrbWVsZHVuZ3Njb2Rlc18yMDI2LTAyLTAzX0ZWLnBkZiIsInBhZ2UiOjEyN30.8hhL1imAFkTW8P9Makg7GZuIKzP1cyx43oeYtXNZ1vM/FinTS_Rueckmeldungscodes_2026-02-03_FV.pdf
[msg-gv]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL2ZpbnRzdjMvRmluVFNfMy4wX01lc3NhZ2VzX0dlc2NoYWVmdHN2b3JmYWVsbGVfMjAyMi0wNC0xNV9maW5hbF92ZXJzaW9uLnBkZiIsInBhZ2UiOjEyN30.lQWcuMu1hwgcka4KkyQWYaSWMGa6ETrHxLvrnQvlwb8/FinTS_3.0_Messages_Geschaeftsvorfaelle_2022-04-15_final_version.pdf
[msg-vop]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL2ZpbnRzdjMvRmluVFNfMy4wX01lc3NhZ2VzX0dlc2NoYWVmdHN2b3JmYWVsbGVfVk9QXzEuMDFfMjAyNV8wNl8yN19GVi5wZGYiLCJwYWdlIjoxMjd9.FKIdbUQH2nxzu9PvpvW1JuysD7MHsYQZNZeK3Mlu3Ak/FinTS_3.0_Messages_Geschaeftsvorfaelle_VOP_1.01_2025_06_27_FV.pdf
[msg-fin]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL2ZpbnRzdjQvRmluVFNfNC4xX01lc3NhZ2VzX0ZpbmFuemRhdGVuZm9ybWF0ZV8yMDE0LTAxLTIwLUZWLnBkZiIsInBhZ2UiOjEyN30.Kod4CRSbwf-CxkFY7lThgRhhSCfiEr-xPzwvBhzxCJ4/FinTS_4.1_Messages_Finanzdatenformate_2014-01-20-FV.pdf
[echtzeit]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL2ZpbnRzdjMvRmluVFMgMy4wX0VjaHR6ZWl0YmVuYWNocmljaHRpZ3VuZ2VuLTE2LTEyLTIwMjEtZmluYWxfdmVyc2lvbi5wZGYiLCJwYWdlIjoxMjd9.ayA3ScIiMe1EjTffZVXzNNlHSVySfz24FeAhLvoAutI/FinTS%203.0_Echtzeitbenachrichtigungen-16-12-2021-final_version.pdf
[sec-hbci]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL2ZpbnRzdjMvRmluVFNfMy4wX1NlY3VyaXR5X1NpY2hlcmhlaXRzdmVyZmFocmVuX0hCQ0lfUmVsXzIwMjQtMDYtMTFfZmluYWxfdmVyc2lvbi5wZGYiLCJwYWdlIjoxMjd9.8xM2eSiSAjDPY68KZRN3fjD_hD364m34uv0Fm3_WJTc/FinTS_3.0_Security_Sicherheitsverfahren_HBCI_Rel_2024-06-11_final_version.pdf
[sec-pintan]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL2ZpbnRzdjMvRmluVFNfMy4wX1NlY3VyaXR5X1NpY2hlcmhlaXRzdmVyZmFocmVuX1BJTlRBTl8yMDIwLTA3LTEwX2ZpbmFsX3ZlcnNpb24ucGRmIiwicGFnZSI6MTI3fQ.4Ac05fI_l4FPaxJqrKJrcZwi4SSrQA2c1uT1YjqC4C8/FinTS_3.0_Security_Sicherheitsverfahren_PINTAN_2020-07-10_final_version.pdf
[sec-secoder]: https://www.fints.org/securedl/sdl-eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJpYXQiOjE3NzI5NjAxNTcsImV4cCI6MTc3MzA1MDE1NywidXNlciI6MCwiZ3JvdXBzIjpbMCwtMV0sImZpbGUiOiJmaWxlYWRtaW4vc2VjdXJlZC9kb2t1bWVudGUvc3BlemlmaWthdGlvbl9kZXV0c2NoL2ZpbnRzdjMvRmluVFNfMy4wX1NlY3VyaXR5X0FsdGVybmF0aXZlX1NpY2hlcmhlaXRzdmVyZmFocmVuX1JlbC5fMjAyNS0wNi0wNl9GVi5wZGYiLCJwYWdlIjoxMjd9.dsf02hnVOZ2_bVDgkssS86SmW3oOxr_4vFY4AW2fKOo/FinTS_3.0_Security_Alternative_Sicherheitsverfahren_Rel._2025-06-06_FV.pdf

Official source: <https://www.fints.org/>

## License Terms

The license terms are reproduced below in the original German. If you do not understand German, consult a qualified translator before relying on these documents.

> Die vorliegende Schnittstellenspezifikation für eine automatisiert nutzbare multibankfähige Banking-Schnittstelle (im Folgenden: Schnittstellenspezifikation) wurde im Auftrag der Deutschen Kreditwirtschaft entwickelt. Sie wird hiermit zur Implementation in Kunden- und Kreditinstitutssysteme freigegeben.
>
> Die Schnittstellenspezifikation ist urheberrechtlich geschützt. Zur Implementation in Kunden- und Kreditinstitutssysteme wird interessierten Herstellern unentgeltlich ein einfaches Nutzungsrecht eingeräumt. Im Rahmen des genannten Zwecks darf die Schnittstellenspezifikation auch - in unveränderter Form - vervielfältigt und zu den nachstehenden Bedingungen verbreitet werden.
>
> Umgestaltungen, Bearbeitungen, Übersetzungen und jegliche Änderung der Schnittstellenspezifikation sind untersagt. Kennzeichnungen, Copyright-Vermerke und Eigentumsangaben dürfen in keinem Fall geändert werden.
>
> Im Hinblick auf die Unentgeltlichkeit des eingeräumten Nutzungsrechts wird keinerlei Gewährleistung oder Haftung für Fehler der Schnittstellenspezifikation oder die ordnungsgemäße Funktion der auf ihr beruhenden Produkte übernommen. Die Hersteller sind aufgefordert, Fehler oder Auslegungsspielräume der Spezifikation, die die ordnungsgemäße Funktion oder Multibankfähigkeit von Kundenprodukten behindern, der Deutschen Kreditwirtschaft zu melden. Es wird weiterhin ausdrücklich darauf hingewiesen, dass Änderungen der Schnittstellenspezifikation durch Die Deutsche Kreditwirtschaft jederzeit und ohne vorherige Ankündigung möglich sind.
>
> Eine Weitergabe der Schnittstellenspezifikation durch den Hersteller an Dritte darf nur unentgeltlich, in unveränderter Form und zu den vorstehenden Bedingungen erfolgen.
