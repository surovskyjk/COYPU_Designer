# Words of the trade

One thing has one word in each language, in the app, in the calculation sheet and in the report. Czech is the first language of these words.

The Czech words of the layers, the track and the welded rail were compared with SŽ S4 (2025), Železniční spodek, annex 1, with
SŽ S3/2, Bezstyková kolej, change 1 (2025), and with TNŽ 01 0101-1 (2011). Where these differ, the newest one counts: a *podkladní vrstva*
lies under the *zemní pláň*, as in S4.

- *Modul přetvárnosti* belongs to a surface, measured or calculated. *Modul deformace materiálu* belongs to the material of a layer, the input.
- Three temperatures of the welded rail have three words, as in TNŽ 01 0101-1. *Neutrální teplota* is the one without thermal force; the program
  calculates with it, so the input and the result have this word. *Upínací teplota* is the one at which the rail was welded and fastened; the
  program works it out from tensioning and then takes it as the neutral one. *Dovolená upínací teplota* is the range that a rule permits for it;
  the program does not know it and does not compare with it.
- Not in these three: *modul podloží*, *součinitel ložnosti*, *dynamický součinitel*, *nápravové zatížení*, *uvolněná délka* and *mezera po lomu kolejnice*.

**The German words have not been read by a railway engineer who speaks German.** The last column says where a word was seen in use. A word without a
place is marked: it is a translation, and it needs that check first.

| Czech | English | German | Where the German word was seen |
|---|---|---|---|
| železniční svršek | superstructure | Oberbau | [1] |
| železniční spodek | substructure | Unterbau | [1] |
| kolejové lože | ballast | Schotter | [2]; [1] says Bettung |
| pláň tělesa železničního spodku | formation | Planum | [1] |
| konstrukční vrstva | sub-ballast layer | Schutzschicht | [1], the layers between Planum and Erdplanum |
| zemní pláň | subgrade surface | Erdplanum | [1], [5] |
| podkladní vrstva | base layer | Tragschicht | **to be checked.** [1] uses the word for a task of the Schutzschicht, and [5] for the konstrukční vrstva, not for a layer below the Erdplanum |
| subpláň | underside of the base layer | Erdplanumsunterfläche | [5]; **to be checked:** seen in this Czech standard only, and [1] has Untergrundplanum for the top of the natural ground |
| aktivní zóna | active zone | Aktivzone | [5] |
| rostlý terén | natural ground | Gewachsener Boden | [1] says gewachsener Untergrund |
| násep | embankment | Damm | [5] |
| stavba železničního spodku | structure | Kunstbauwerk | [5], as Kunstbauten |
| modul deformace materiálu | deformation modulus, of a layer | Verformungsmodul | [5] |
| modul přetvárnosti | deformation modulus, on a surface | Verformungsmodul | [5] |
| bezstyková kolej | continuous welded rail | Lückenloses Gleis | [3], [5] |
| neutrální teplota | neutral temperature | Neutraltemperatur | [4]; [5] says Null-Temperatur |
| upínací teplota | fastening temperature | Verspannungstemperatur | [5]; **to be checked:** [3] and [4] say Verspanntemperatur, also for the neutral one |
| dovolená upínací teplota | allowable fastening temperature | Soll-Verspannungstemperatur | [5] |
| délka dýchajícího konce | breathing length | Atmungslänge | [4] |
| uvolněná délka | freed length | Gelöste Länge | **to be checked** |
| podélný odpor | longitudinal resistance | Längsverschiebewiderstand | [3], [5] |
| mezera po lomu kolejnice | gap after a rail break | Bruchlücke | [3] |
| rozdělení pražců | sleeper spacing | Schwellenabstand | [2]; [5] says Schwellenteilung |
| podepření jednoho pásu | support of one rail | Lagerung einer Schiene | **to be checked** |
| stav koleje (φ) | condition of the track | Oberbauzustand | [2] |
| součinitel statistické jistoty (t) | statistical certainty | statistische Sicherheit | [2] |
| kolová síla | wheel load | Radlast | [2]; [5] says Radkraft |
| nápravové zatížení | axle load | Achslast | [2] |
| součinitel ložnosti | bedding modulus | Bettungsmodul | [2] |

[1] TU Dresden, Professur für Gestaltung von Bahnanlagen: Grundlagen des Eisenbahnunterbaus, slides without a date.
<https://tu-dresden.de/bu/verkehr/ibv/gvb/ressourcen/dateien/download_gvb/lehrmaterialien/Aufbau_V/A-12f.pdf>
[2] Systemführerschaft Interaktion Fahrzeug – Fahrweg Meterspur: Anleitung Berechnungstool nach Zimmermann, Switzerland, 14 September 2022.
<https://www.railplus.ch/hubfs/RAILplus-SF-P4-2022_Anleitung%20des%20Fahrbahnsteifigkeitsberechnungstool%20nach%20Zimmermann.pdf>

[3] M. Wenner: Messtechnische Validierung der Modelle zum Langzeitverhalten der Gleis-Tragwerks-Interaktion, dissertation, Leibniz Universität
Hannover, 2020. <https://repo.uni-hannover.de/server/api/core/bitstreams/455123d8-7146-4901-b82d-ee7a30f5324d/content>

[4] TU München: Modulprüfung Verkehrswegebau, Fragenkatalog für 1. Teil, without a date, read as a copy at
<https://www.studocu.com/de/document/technische-universitat-munchen/grundbau-und-bodenmechanik-erganzungsmodul/probeklausur-fragen/8972781>

[5] TNŽ 01 0101-1, Provozování dráhy – Názvosloví – Část 1: Železniční stavebnictví, May 2011. A Czech standard that names a German word for each
term, not a German text.

These places show how a word is used. They are not sources of any formula or value of the program.
