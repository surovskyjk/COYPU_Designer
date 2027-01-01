//! The texts of the program in English, Czech and German. The English ones are those in the code, word for word; a test
//! build stops where one of them is missing here. Names of authors, titles of sources and symbols stay as they are.

/// English, Czech, German.
pub(super) const TEXTS: &[[&str; 3]] = &[
    // ------------------------------------------------------------------------------------------------ methods
    [
        "Method of equivalent thickness (Odemark, with Boussinesq's settlements)",
        "Metoda ekvivalentní tloušťky (Odemark, se sedáním podle Boussinesqa)",
        "Methode der äquivalenten Dicke (Odemark, mit Setzungen nach Boussinesq)",
    ],
    [
        "s_0, s_h and s_e are the settlement s below the depths 0, h and h_e.",
        "s_0, s_h a s_e je sedání s pod hloubkami 0, h a h_e.",
        "s_0, s_h und s_e sind die Setzung s unterhalb der Tiefen 0, h und h_e.",
    ],
    [
        "Linear elasticity, one Poisson's ratio for all layers, bonded layers. Refused where a layer is softer than the \
         equivalent modulus below it. An approximation that takes everything below a layer as one homogeneous half-space: \
         several layers can overstate the modulus against layered_elastic.",
        "Lineární pružnost, jedno Poissonovo číslo pro všechny vrstvy, spojené vrstvy. Vrstva měkčí než ekvivalentní \
         modul pod ní se odmítne. Přibližná metoda, která vše pod vrstvou bere jako jeden stejnorodý poloprostor: \
         při více vrstvách může být modul vyšší než podle přesného řešení (layered_elastic).",
        "Lineare Elastizität, eine Querdehnzahl für alle Schichten, verbundene Schichten. Eine Schicht, die weicher ist \
         als der äquivalente Modul darunter, wird abgelehnt. Eine Näherung, die alles unter einer Schicht als einen \
         homogenen Halbraum nimmt: Bei mehreren Schichten kann der Modul über dem der genauen Lösung \
         (layered_elastic) liegen.",
    ],
    [
        "Arctangent formula for two layers, applied from the bottom up (Ivanov, DORNII method)",
        "Arkustangentový vzorec pro dvě vrstvy, použitý postupně zdola nahoru (Ivanov, metoda DORNII)",
        "Arkustangens-Formel für zwei Schichten, von unten nach oben angewandt (Ivanov, DORNII-Verfahren)",
    ],
    [
        "Two-layer steps with h/D ≤ 2 and each layer at least as stiff as the equivalent modulus below it. For thick layers \
         the formula rises above the modulus of the layer itself; such a result is refused. As with odemark, several \
         layers can overstate the modulus against layered_elastic.",
        "Kroky po dvou vrstvách s h/D ≤ 2; každá vrstva je alespoň tak tuhá jako ekvivalentní modul pod ní. U tlustých \
         vrstev vzorec přesáhne modul samotné vrstvy; takový výsledek se odmítne. Stejně jako u metody odemark může být \
         při více vrstvách modul vyšší než podle přesného řešení (layered_elastic).",
        "Schritte mit je zwei Schichten mit h/D ≤ 2; jede Schicht mindestens so steif wie der äquivalente Modul darunter. \
         Bei dicken Schichten steigt die Formel über den Modul der Schicht selbst; ein solches Ergebnis wird abgelehnt. \
         Wie bei odemark kann der Modul bei mehreren Schichten über dem der genauen Lösung (layered_elastic) liegen.",
    ],
    [
        "Exact linear-elastic solution of the layered half-space (Burmister's problem)",
        "Přesné lineárně pružné řešení vrstevnatého poloprostoru (Burmisterova úloha)",
        "Genaue linear-elastische Lösung des geschichteten Halbraums (Problem von Burmister)",
    ],
    [
        "Linear elasticity, one Poisson's ratio for all layers, bonded layers of unlimited width. Layers may be softer or \
         stiffer than those below.",
        "Lineární pružnost, jedno Poissonovo číslo pro všechny vrstvy, spojené vrstvy neomezené šířky. Vrstvy mohou být \
         měkčí i tužší než vrstvy pod nimi.",
        "Lineare Elastizität, eine Querdehnzahl für alle Schichten, verbundene Schichten von unbegrenzter Breite. Schichten \
         dürfen weicher oder steifer sein als die darunter.",
    ],
    [
        "Infinite beam on an elastic foundation (Winkler, Zimmermann)",
        "Nekonečný nosník na pružném podkladu (Winkler, Zimmermann)",
        "Unendlicher Balken auf elastischer Bettung (Winkler, Zimmermann)",
    ],
    [
        "The track modulus is k as given, or it follows from the stiffness c of one support or from the bedding modulus C.",
        "Modul podloží k je zadán, nebo plyne z tuhosti c jedné podpory nebo ze součinitele ložnosti C.",
        "Der Gleismodul k ist gegeben, oder er folgt aus der Steifigkeit c eines Stützpunkts oder aus dem Bettungsmodul C.",
    ],
    [
        "Linear and evenly spread support, sleeper spacing up to 1.0·Λ (the program's own bound). Shear deformation, the \
         track's own weight, lateral forces and thermal stress are left out. Negative support reactions are kept in the \
         sum; the report gives the greatest uplift.",
        "Lineární a rovnoměrně rozložené podepření, rozdělení pražců do 1,0·Λ (vlastní mez programu). Smykové přetvoření, \
         vlastní tíha koleje, příčné síly a napětí od teploty nejsou zahrnuty. Záporné reakce podpor zůstávají v součtu; \
         protokol uvádí největší nadzdvižení.",
        "Lineare und gleichmäßig verteilte Lagerung, Schwellenabstand bis 1,0·Λ (eigene Grenze des Programms). \
         Schubverformung, Eigengewicht des Gleises, Querkräfte und Temperaturspannungen sind nicht erfasst. Negative \
         Stützkräfte bleiben in der Summe; der Bericht nennt die größte Abhebung.",
    ],
    [
        "Dynamic factor from speed and track condition (Eisenmann)",
        "Dynamický součinitel z rychlosti a stavu koleje (Eisenmann)",
        "Dynamischer Faktor aus Geschwindigkeit und Oberbauzustand (Eisenmann)",
    ],
    [
        "Speeds up to 200 km/h, φ from 0.1 (very good track) to 0.3 (bad track), t from 0 to 3. For t, Esveld takes 3 for \
         the rail and its supports, 2 for the ballast and 1 for the formation; the Compendium takes 2 for the ground as \
         well.",
        "Rychlosti do 200 km/h, φ od 0,1 (velmi dobrá kolej) do 0,3 (špatná kolej), t od 0 do 3. Pro t bere Esveld 3 pro \
         kolejnici a její podpory, 2 pro kolejové lože a 1 pro pláň tělesa železničního spodku; Compendium bere 2 i \
         pro zeminu.",
        "Geschwindigkeiten bis 200 km/h, φ von 0,1 (sehr gutes Gleis) bis 0,3 (schlechtes Gleis), t von 0 bis 3. Für t \
         nimmt Esveld 3 für die Schiene und ihre Stützpunkte, 2 für den Schotter und 1 für das Planum; das Compendium \
         nimmt 2 auch für den Untergrund.",
    ],
    [
        "Dynamic factor given by the user",
        "Dynamický součinitel zadaný uživatelem",
        "Vom Benutzer gegebener dynamischer Faktor",
    ],
    [
        "The factors are used as given, without unit.",
        "Součinitele se použijí tak, jak jsou zadány, bez jednotky.",
        "Die Faktoren werden so verwendet, wie sie gegeben sind, ohne Einheit.",
    ],
    ["Factors from 1 to 5.", "Součinitele od 1 do 5.", "Faktoren von 1 bis 5."],
    [
        "Spread of the load through the ballast at a constant angle",
        "Roznos zatížení kolejovým ložem pod stálým úhlem",
        "Lastausbreitung durch den Schotter unter einem festen Winkel",
    ],
    [
        "The last formula holds where L exceeds the distance s of the rails.",
        "Poslední vzorec platí, kde L přesahuje vzdálenost kolejnic s.",
        "Die letzte Formel gilt, wo L größer ist als der Abstand s der Schienen.",
    ],
    [
        "Average pressure on the spread area, not its peak. θ from 14° to 45°: sources differ widely, from 14° to 20° by the \
         kind of ballast (J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure, section 2.4.4) over 26.6° \
         (Indraratna et al.) to 45° (R. Menius and V. Matthews (2017), Bahnbau und Bahninfrastruktur, fig. 10.1, in the \
         ground). Where the areas of neighbouring sleepers would overlap, the neighbours are taken as fully loaded.",
        "Průměrný tlak na roznesené ploše, ne jeho špička. θ od 14° do 45°: zdroje se velmi liší, od 14° do 20° podle \
         druhu štěrku (J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure, oddíl 2.4.4) přes 26,6° \
         (Indraratna et al.) po 45° (R. Menius a V. Matthews (2017), Bahnbau und Bahninfrastruktur, obr. 10.1, v zemině). \
         Kde by se plochy sousedních pražců překrývaly, berou se sousední pražce jako plně zatížené.",
        "Mittlerer Druck auf der Ausbreitungsfläche, nicht seine Spitze. θ von 14° bis 45°: Die Quellen weichen stark \
         voneinander ab, von 14° bis 20° je nach Schotter (J. Holzfeind et al. (Hrsg., 2026), Handbook Railway \
         Infrastructure, Abschnitt 2.4.4) über 26,6° (Indraratna et al.) bis 45° (R. Menius und V. Matthews (2017), \
         Bahnbau und Bahninfrastruktur, Bild 10.1, im Boden). Wo sich die Flächen benachbarter Schwellen überlagern \
         würden, gelten die Nachbarn als voll belastet.",
    ],
    [
        "Elastic half-space under the loaded areas of all sleepers (Boussinesq, integrated over rectangles)",
        "Pružný poloprostor pod zatíženými plochami všech pražců (Boussinesq, integrace přes obdélníky)",
        "Elastischer Halbraum unter den Lastflächen aller Schwellen (Boussinesq, über Rechtecke integriert)",
    ],
    [
        "The areas under both rails and under the neighbouring sleepers are added: z = 0 for this rail and z = s for the \
         other one.",
        "Sčítají se plochy pod oběma kolejnicemi a pod sousedními pražci: z = 0 pro tuto kolejnici a z = s pro druhou.",
        "Die Flächen unter beiden Schienen und unter den Nachbarschwellen werden addiert: z = 0 für diese Schiene und \
         z = s für die andere.",
    ],
    [
        "Ballast and ground as one homogeneous elastic half-space, uniform pressure under the sleeper, pressure at the point \
         below the middle of the most loaded area.",
        "Kolejové lože a zemina jako jeden stejnorodý pružný poloprostor, rovnoměrný tlak pod pražcem, tlak v bodě pod \
         středem nejvíce zatížené plochy.",
        "Schotter und Boden als ein homogener elastischer Halbraum, gleichmäßiger Druck unter der Schwelle, Druck im \
         Punkt unter der Mitte der am stärksten belasteten Fläche.",
    ],
    [
        "Thermal force of a fully restrained rail",
        "Síla od teploty v plně sevřené kolejnici",
        "Temperaturkraft einer vollständig festgehaltenen Schiene",
    ],
    [
        "Elastic steel, straight track, no movement of the rail in the middle, no creep and no braking force.",
        "Pružná ocel, přímá kolej, bez posunu kolejnice uprostřed, bez putování kolejnic a bez brzdných sil.",
        "Elastischer Stahl, gerades Gleis, keine Bewegung der Schiene in der Mitte, kein Wandern und keine Bremskräfte.",
    ],
    [
        "Neutral temperature given by the user",
        "Neutrální teplota zadaná uživatelem",
        "Vom Benutzer gegebene Neutraltemperatur",
    ],
    [
        "The neutral temperature is used as given.",
        "Neutrální teplota se použije tak, jak je zadána.",
        "Die Neutraltemperatur wird so verwendet, wie sie gegeben ist.",
    ],
    [
        "Neutral temperatures from −20 °C to 60 °C.",
        "Neutrální teploty od −20 °C do 60 °C.",
        "Neutraltemperaturen von −20 °C bis 60 °C.",
    ],
    [
        "Neutral temperature from the extension of a freed rail",
        "Upínací teplota z prodloužení uvolněné kolejnice, použitá jako neutrální teplota",
        "Neutraltemperatur aus der Verlängerung einer gelösten Schiene",
    ],
    [
        "The rail lies free of friction over the whole length L_f and is fixed at both ends of it. The result must lie \
         between −20 °C and 60 °C.",
        "Kolejnice leží bez tření po celé délce L_f a na obou jejích koncích je pevně upnuta. Výsledek musí ležet mezi \
         −20 °C a 60 °C.",
        "Die Schiene liegt auf der ganzen Länge L_f reibungsfrei und ist an beiden Enden festgehalten. Das Ergebnis muss \
         zwischen −20 °C und 60 °C liegen.",
    ],
    [
        "Constant longitudinal resistance (rigid-plastic)",
        "Stálý podélný odpor (tuhoplastický)",
        "Konstanter Längsverschiebewiderstand (starr-plastisch)",
    ],
    [
        "Quasi-static, one temperature along the rail, the same resistance on both sides, no resistance of a joint. The rail \
         must be at least twice as long as the breathing length.",
        "Kvazistatický děj, jedna teplota po délce kolejnice, stejný odpor na obou stranách, bez odporu styku. Kolejnice \
         musí být alespoň dvakrát delší než délka dýchajícího konce.",
        "Quasistatisch, eine Temperatur über die Länge der Schiene, gleicher Widerstand auf beiden Seiten, kein Widerstand \
         eines Stoßes. Die Schiene muss mindestens doppelt so lang sein wie die Atmungslänge.",
    ],
    [
        "Elastic-plastic longitudinal resistance (bilinear)",
        "Pružnoplastický podélný odpor (bilineární)",
        "Elastisch-plastischer Längsverschiebewiderstand (bilinear)",
    ],
    [
        "The resistance grows evenly up to the displacement u_0 and stays the same beyond it. The rail slides where N is above \
         N_0. The breathing length reaches to where 99 % of the thermal force acts.",
        "Odpor roste rovnoměrně až do posunu u_0 a dále se nemění. Kolejnice prokluzuje, kde je N větší než N_0. Dýchající \
         konec sahá tam, kde působí 99 % síly od teploty.",
        "Der Widerstand wächst gleichmäßig bis zur Verschiebung u_0 und bleibt danach gleich. Die Schiene gleitet, wo N \
         größer ist als N_0. Die Atmungslänge reicht bis dahin, wo 99 % der Temperaturkraft wirken.",
    ],
    [
        "Loading in one direction only: the path back after a change of temperature is not followed. Otherwise as in constant.",
        "Zatížení jen jedním směrem: cesta zpět po změně teploty se nesleduje. Jinak jako u stálého odporu.",
        "Belastung nur in einer Richtung: Der Rückweg nach einer Temperaturänderung wird nicht verfolgt. Sonst wie beim \
         konstanten Widerstand.",
    ],
    // --------------------------------------------------------------------------- symbols: layers under a load plate
    ["Radius of the load plate", "Poloměr zatěžovací desky", "Radius der Lastplatte"],
    ["radius of the load plate", "poloměr zatěžovací desky", "Radius der Lastplatte"],
    ["diameter of the load plate", "průměr zatěžovací desky", "Durchmesser der Lastplatte"],
    [
        "Equivalent thickness of the layer, in the material below it",
        "Ekvivalentní tloušťka vrstvy v materiálu pod ní",
        "Äquivalente Dicke der Schicht im Material darunter",
    ],
    ["thickness of the layer", "tloušťka vrstvy", "Dicke der Schicht"],
    ["correction factor", "opravný součinitel", "Korrekturfaktor"],
    ["modulus of the layer", "modul deformace materiálu vrstvy", "Verformungsmodul der Schicht"],
    [
        "modulus of the subgrade",
        "modul přetvárnosti pod nejnižší vrstvou",
        "Verformungsmodul unter der untersten Schicht",
    ],
    [
        "modulus of the formation",
        "modul přetvárnosti pláně tělesa železničního spodku",
        "Verformungsmodul des Planums",
    ],
    [
        "modulus of the subgrade surface",
        "modul přetvárnosti zemní pláně",
        "Verformungsmodul des Erdplanums",
    ],
    [
        "modulus under the base layer",
        "modul přetvárnosti subpláně",
        "Verformungsmodul unter der Tragschicht",
    ],
    [
        "equivalent modulus below the layer",
        "ekvivalentní modul přetvárnosti pod vrstvou",
        "äquivalenter Modul unter der Schicht",
    ],
    [
        "Equivalent modulus on top of the layer",
        "Ekvivalentní modul přetvárnosti na povrchu vrstvy",
        "Äquivalenter Modul auf der Schicht",
    ],
    [
        "Settlement below a depth, as a multiple of p·r/E",
        "Sedání pod danou hloubkou jako násobek p·r/E",
        "Setzung unterhalb einer Tiefe als Vielfaches von p·r/E",
    ],
    ["depth", "hloubka", "Tiefe"],
    ["depth of the surface", "hloubka povrchu", "Tiefe der Oberfläche"],
    ["Poisson's ratio", "Poissonovo číslo", "Querdehnzahl"],
    ["Poisson's ratio of all layers", "Poissonovo číslo všech vrstev", "Querdehnzahl aller Schichten"],
    [
        "settlement of the whole half-space",
        "sedání celého poloprostoru",
        "Setzung des ganzen Halbraums",
    ],
    [
        "settlement below the thickness of the layer",
        "sedání pod tloušťkou vrstvy",
        "Setzung unterhalb der Schichtdicke",
    ],
    [
        "settlement below the equivalent thickness",
        "sedání pod ekvivalentní tloušťkou",
        "Setzung unterhalb der äquivalenten Dicke",
    ],
    [
        "Ratio of the thicknesses in the two materials",
        "Poměr tlouštěk v obou materiálech",
        "Verhältnis der Dicken in den beiden Materialien",
    ],
    [
        "ratio of the thicknesses in the two materials",
        "poměr tlouštěk v obou materiálech",
        "Verhältnis der Dicken in den beiden Materialien",
    ],
    [
        "further settlement through everything below the layer",
        "další sedání od všeho pod vrstvou",
        "weitere Setzung durch alles unter der Schicht",
    ],
    [
        "The settlement of the surface is an integral over all wave numbers of the load, from the equations of elasticity for \
         every layer. It is worked out by numbers. This is the part beyond the settlement that the top layer's material \
         alone would show, as a multiple of p·r/E_1.",
        "Sedání povrchu je integrál přes všechna vlnová čísla zatížení, z rovnic pružnosti pro každou vrstvu. Počítá se \
         číselně. Toto je část nad sedání, které by měl samotný materiál horní vrstvy, jako násobek p·r/E_1.",
        "Die Setzung der Oberfläche ist ein Integral über alle Wellenzahlen der Last aus den Gleichungen der Elastizität \
         für jede Schicht. Es wird numerisch berechnet. Dies ist der Teil über die Setzung hinaus, die das Material der \
         obersten Schicht allein zeigen würde, als Vielfaches von p·r/E_1.",
    ],
    // ------------------------------------------------------------------------------ symbols: rail, sleeper, ballast
    ["Dynamic factor", "Dynamický součinitel", "Dynamischer Faktor"],
    ["statistical certainty", "součinitel statistické jistoty", "Faktor der statistischen Sicherheit"],
    ["condition of the track", "stav koleje", "Oberbauzustand"],
    ["speed", "rychlost", "Geschwindigkeit"],
    [
        "dynamic factor for the rail and the sleeper",
        "dynamický součinitel pro kolejnici a pražec",
        "dynamischer Faktor für Schiene und Schwelle",
    ],
    [
        "dynamic factor for the pressure on the ballast",
        "dynamický součinitel pro tlak na kolejové lože",
        "dynamischer Faktor für den Druck auf den Schotter",
    ],
    [
        "dynamic factor for the pressure under the ballast",
        "dynamický součinitel pro tlak pod kolejovým ložem",
        "dynamischer Faktor für den Druck unter dem Schotter",
    ],
    [
        "Track modulus for one rail, from the stiffness of a support",
        "Modul podloží pro jeden kolejnicový pás z tuhosti podpory",
        "Gleismodul für eine Schiene aus der Steifigkeit eines Stützpunkts",
    ],
    [
        "Track modulus for one rail, from the bedding modulus",
        "Modul podloží pro jeden kolejnicový pás ze součinitele ložnosti",
        "Gleismodul für eine Schiene aus dem Bettungsmodul",
    ],
    [
        "track modulus for one rail",
        "modul podloží pro jeden kolejnicový pás",
        "Gleismodul für eine Schiene",
    ],
    [
        "stiffness of one support of one rail",
        "tuhost jedné podpory jednoho kolejnicového pásu",
        "Steifigkeit eines Stützpunkts einer Schiene",
    ],
    [
        "bedding modulus under the sleeper",
        "součinitel ložnosti pod pražcem",
        "Bettungsmodul unter der Schwelle",
    ],
    ["sleeper spacing", "rozdělení pražců", "Schwellenabstand"],
    [
        "width of the loaded area, along the track",
        "šířka zatížené plochy ve směru koleje",
        "Breite der Lastfläche längs des Gleises",
    ],
    [
        "length of the loaded area, across the track",
        "délka zatížené plochy napříč koleje",
        "Länge der Lastfläche quer zum Gleis",
    ],
    [
        "Characteristic length of the rail on its support",
        "Charakteristická délka kolejnice na jejím podepření",
        "Charakteristische Länge der Schiene auf ihrer Bettung",
    ],
    ["characteristic length", "charakteristická délka", "charakteristische Länge"],
    [
        "modulus of elasticity of the rail",
        "modul pružnosti kolejnice",
        "Elastizitätsmodul der Schiene",
    ],
    [
        "second moment of area of the rail",
        "moment setrvačnosti průřezu kolejnice",
        "Flächenträgheitsmoment der Schiene",
    ],
    [
        "Distance from a wheel, in characteristic lengths",
        "Vzdálenost od kola v charakteristických délkách",
        "Abstand von einem Rad in charakteristischen Längen",
    ],
    [
        "distance from the wheel, in characteristic lengths",
        "vzdálenost od kola v charakteristických délkách",
        "Abstand vom Rad in charakteristischen Längen",
    ],
    ["place along the rail", "místo na kolejnici", "Stelle auf der Schiene"],
    ["position of the wheel", "poloha kola", "Lage des Rades"],
    [
        "Share of a wheel in the deflection, by its distance",
        "Podíl kola na průhybu podle jeho vzdálenosti",
        "Anteil eines Rades an der Durchbiegung nach seinem Abstand",
    ],
    [
        "share of the wheel in the deflection",
        "podíl kola na průhybu",
        "Anteil des Rades an der Durchbiegung",
    ],
    [
        "Share of a wheel in the bending moment, by its distance",
        "Podíl kola na ohybovém momentu podle jeho vzdálenosti",
        "Anteil eines Rades am Biegemoment nach seinem Abstand",
    ],
    [
        "share of the wheel in the bending moment",
        "podíl kola na ohybovém momentu",
        "Anteil des Rades am Biegemoment",
    ],
    [
        "Load of a wheel, weighted by its share in the deflection",
        "Kolová síla vážená podílem kola na průhybu",
        "Radlast, gewichtet mit ihrem Anteil an der Durchbiegung",
    ],
    ["load of the wheel", "kolová síla", "Radlast"],
    [
        "loads of the wheels, weighted by their shares",
        "kolové síly vážené jejich podíly",
        "Radlasten, gewichtet mit ihren Anteilen",
    ],
    ["Deflection of the rail", "Průhyb kolejnice", "Durchbiegung der Schiene"],
    [
        "deflection of the rail, negative where it rises",
        "průhyb kolejnice, záporný, kde se zdvihá",
        "Durchbiegung der Schiene, negativ, wo sie sich hebt",
    ],
    [
        "deflection at that place, negative where the rail rises",
        "průhyb v tomto místě, záporný, kde se kolejnice zdvihá",
        "Durchbiegung an dieser Stelle, negativ, wo sich die Schiene hebt",
    ],
    [
        "deflection of the rail above the sleeper",
        "průhyb kolejnice nad pražcem",
        "Durchbiegung der Schiene über der Schwelle",
    ],
    [
        "Part of a wheel in the bending moment",
        "Příspěvek kola k ohybovému momentu",
        "Beitrag eines Rades zum Biegemoment",
    ],
    ["Uplift of the rail", "Nadzdvižení kolejnice", "Abhebung der Schiene"],
    [
        "Bending moment with tension in the rail head",
        "Ohybový moment s tahem v hlavě kolejnice",
        "Biegemoment mit Zug im Schienenkopf",
    ],
    [
        "bending moment, negative with tension in the head",
        "ohybový moment, záporný při tahu v hlavě",
        "Biegemoment, negativ bei Zug im Kopf",
    ],
    [
        "bending moment at that place, negative with tension in the head",
        "ohybový moment v tomto místě, záporný při tahu v hlavě",
        "Biegemoment an dieser Stelle, negativ bei Zug im Kopf",
    ],
    [
        "greatest bending moment with tension in the foot",
        "největší ohybový moment s tahem v patě",
        "größtes Biegemoment mit Zug im Fuß",
    ],
    ["greater of the two moments", "větší z obou momentů", "größeres der beiden Momente"],
    ["bending moment of the rail", "ohybový moment kolejnice", "Biegemoment der Schiene"],
    ["bending moment", "ohybový moment", "Biegemoment"],
    ["Bending stress in the rail", "Ohybové napětí v kolejnici", "Biegespannung in der Schiene"],
    ["bending stress in the rail foot", "ohybové napětí v patě kolejnice", "Biegespannung im Schienenfuß"],
    ["bending stress in the rail head", "ohybové napětí v hlavě kolejnice", "Biegespannung im Schienenkopf"],
    ["section modulus", "průřezový modul", "Widerstandsmoment"],
    [
        "section modulus of the rail foot",
        "průřezový modul k patě kolejnice",
        "Widerstandsmoment des Schienenfußes",
    ],
    [
        "section modulus of the rail head",
        "průřezový modul k hlavě kolejnice",
        "Widerstandsmoment des Schienenkopfes",
    ],
    [
        "Load of a sleeper from one rail",
        "Zatížení pražce od jednoho kolejnicového pásu",
        "Belastung einer Schwelle durch eine Schiene",
    ],
    [
        "load of the sleeper from one rail",
        "zatížení pražce od jednoho kolejnicového pásu",
        "Belastung der Schwelle durch eine Schiene",
    ],
    [
        "Pressure between the sleeper and the ballast",
        "Tlak mezi pražcem a kolejovým ložem",
        "Druck zwischen Schwelle und Schotter",
    ],
    [
        "Load of the sleeper for the pressure under the ballast",
        "Zatížení pražce pro tlak pod kolejovým ložem",
        "Belastung der Schwelle für den Druck unter dem Schotter",
    ],
    [
        "load of the sleeper for the pressure under the ballast",
        "zatížení pražce pro tlak pod kolejovým ložem",
        "Belastung der Schwelle für den Druck unter dem Schotter",
    ],
    [
        "Load of a sleeper in the row, zero where the rail rises",
        "Zatížení pražce v řadě, nula, kde se kolejnice zdvihá",
        "Belastung einer Schwelle in der Reihe, null, wo sich die Schiene hebt",
    ],
    ["Place of a sleeper in the row", "Místo pražce v řadě", "Stelle einer Schwelle in der Reihe"],
    [
        "place of the most loaded sleeper",
        "místo nejvíce zatíženého pražce",
        "Stelle der am stärksten belasteten Schwelle",
    ],
    [
        "number of the sleeper, counted from the most loaded one",
        "číslo pražce, počítáno od nejvíce zatíženého",
        "Nummer der Schwelle, von der am stärksten belasteten gezählt",
    ],
    ["place of the greatest value", "místo největší hodnoty", "Stelle des größten Wertes"],
    ["place of the greatest deflection", "místo největšího průhybu", "Stelle der größten Durchbiegung"],
    ["place of the greatest uplift", "místo největšího nadzdvižení", "Stelle der größten Abhebung"],
    [
        "place of the greatest moment with tension in the foot",
        "místo největšího momentu s tahem v patě",
        "Stelle des größten Moments mit Zug im Fuß",
    ],
    [
        "place of the greatest moment with tension in the head",
        "místo největšího momentu s tahem v hlavě",
        "Stelle des größten Moments mit Zug im Kopf",
    ],
    [
        "The place is found by a search along the rail, up to eight characteristic lengths beyond the outer wheels.",
        "Místo se najde prohledáním kolejnice až osm charakteristických délek za krajní kola.",
        "Die Stelle wird durch eine Suche entlang der Schiene gefunden, bis acht charakteristische Längen über die \
         äußeren Räder hinaus.",
    ],
    [
        "Width of the spread area along the track, at most the sleeper spacing",
        "Šířka roznesené plochy ve směru koleje, nejvýše rozdělení pražců",
        "Breite der Ausbreitungsfläche längs des Gleises, höchstens der Schwellenabstand",
    ],
    [
        "Length of the spread area across the track",
        "Délka roznesené plochy napříč koleje",
        "Länge der Ausbreitungsfläche quer zum Gleis",
    ],
    ["width of the spread area", "šířka roznesené plochy", "Breite der Ausbreitungsfläche"],
    ["length of the spread area", "délka roznesené plochy", "Länge der Ausbreitungsfläche"],
    [
        "thickness of the ballast under the sleeper",
        "tloušťka kolejového lože pod pražcem",
        "Dicke des Schotters unter der Schwelle",
    ],
    [
        "angle of the spread, from the vertical",
        "úhel roznosu od svislice",
        "Winkel der Ausbreitung zur Senkrechten",
    ],
    [
        "distance between the middles of the two rails",
        "vzdálenost os obou kolejnic",
        "Abstand der Mitten beider Schienen",
    ],
    [
        "Pressure under the ballast, the areas of the two rails apart",
        "Tlak pod kolejovým ložem, plochy obou kolejnic se nepřekrývají",
        "Druck unter dem Schotter, die Flächen beider Schienen getrennt",
    ],
    [
        "Pressure under the ballast, the areas of the two rails overlapping",
        "Tlak pod kolejovým ložem, plochy obou kolejnic se překrývají",
        "Druck unter dem Schotter, die Flächen beider Schienen überlappen sich",
    ],
    [
        "Pressure of a sleeper on the ballast",
        "Tlak pražce na kolejové lože",
        "Druck einer Schwelle auf den Schotter",
    ],
    [
        "pressure of the sleeper on the ballast",
        "tlak pražce na kolejové lože",
        "Druck der Schwelle auf den Schotter",
    ],
    [
        "Distance of a sleeper from the most loaded one",
        "Vzdálenost pražce od nejvíce zatíženého",
        "Abstand einer Schwelle von der am stärksten belasteten",
    ],
    [
        "Share of the pressure that arrives under the corner of a rectangle",
        "Podíl tlaku, který se přenese pod roh obdélníku",
        "Anteil des Drucks, der unter der Ecke eines Rechtecks ankommt",
    ],
    [
        "width of the rectangle over the depth",
        "šířka obdélníku dělená hloubkou",
        "Breite des Rechtecks geteilt durch die Tiefe",
    ],
    [
        "length of the rectangle over the depth",
        "délka obdélníku dělená hloubkou",
        "Länge des Rechtecks geteilt durch die Tiefe",
    ],
    [
        "Share of the pressure of a loaded area that arrives at the point",
        "Podíl tlaku zatížené plochy, který se přenese do bodu",
        "Anteil des Drucks einer Lastfläche, der im Punkt ankommt",
    ],
    ["share of it that arrives at the point", "podíl, který se přenese do bodu", "Anteil, der im Punkt ankommt"],
    [
        "distance of the area's middle, along the track",
        "vzdálenost středu plochy ve směru koleje",
        "Abstand der Flächenmitte längs des Gleises",
    ],
    [
        "distance of the area's middle, across the track",
        "vzdálenost středu plochy napříč koleje",
        "Abstand der Flächenmitte quer zum Gleis",
    ],
    [
        "Part of a loaded area in the pressure under the ballast",
        "Příspěvek zatížené plochy k tlaku pod kolejovým ložem",
        "Beitrag einer Lastfläche zum Druck unter dem Schotter",
    ],
    [
        "vertical pressure under the ballast",
        "svislý tlak pod kolejovým ložem",
        "senkrechter Druck unter dem Schotter",
    ],
    // ------------------------------------------------------------------------------------- symbols: welded rail
    [
        "Neutral temperature after tensioning",
        "Upínací teplota po napnutí, použitá jako neutrální teplota",
        "Neutraltemperatur nach dem Spannen",
    ],
    ["neutral temperature", "neutrální teplota", "Neutraltemperatur"],
    [
        "rail temperature during the work",
        "teplota kolejnice při práci",
        "Schienentemperatur während der Arbeit",
    ],
    [
        "extension by the tensors",
        "prodloužení napínacím zařízením",
        "Verlängerung durch die Spanngeräte",
    ],
    ["freed length", "uvolněná délka", "gelöste Länge"],
    ["thermal expansion of the rail", "teplotní roztažnost kolejnice", "Wärmedehnzahl der Schiene"],
    [
        "Tensile thermal force at the lowest rail temperature",
        "Tahová síla od teploty při nejnižší teplotě kolejnice",
        "Zugkraft aus Temperatur bei der tiefsten Schienentemperatur",
    ],
    [
        "Compressive thermal force at the highest rail temperature",
        "Tlaková síla od teploty při nejvyšší teplotě kolejnice",
        "Druckkraft aus Temperatur bei der höchsten Schienentemperatur",
    ],
    ["cross-section of the rail", "plocha průřezu kolejnice", "Querschnittsfläche der Schiene"],
    ["lowest rail temperature", "nejnižší teplota kolejnice", "tiefste Schienentemperatur"],
    ["highest rail temperature", "nejvyšší teplota kolejnice", "höchste Schienentemperatur"],
    ["Thermal stress", "Napětí od teploty", "Temperaturspannung"],
    ["thermal force", "síla od teploty", "Temperaturkraft"],
    [
        "longitudinal resistance for one rail",
        "podélný odpor pro jeden kolejnicový pás",
        "Längsverschiebewiderstand für eine Schiene",
    ],
    [
        "longitudinal resistance in sliding",
        "podélný odpor při prokluzu",
        "Längsverschiebewiderstand beim Gleiten",
    ],
    [
        "Breathing length with constant resistance",
        "Délka dýchajícího konce při stálém odporu",
        "Atmungslänge bei konstantem Widerstand",
    ],
    ["breathing length", "délka dýchajícího konce", "Atmungslänge"],
    [
        "breathing length: without a force nothing moves",
        "délka dýchajícího konce: bez síly se nic nepohybuje",
        "Atmungslänge: ohne Kraft bewegt sich nichts",
    ],
    [
        "Movement of a free end with constant resistance",
        "Posun volného konce při stálém odporu",
        "Bewegung eines freien Endes bei konstantem Widerstand",
    ],
    [
        "Characteristic length of the elastic part, 1/β",
        "Charakteristická délka pružné části, 1/β",
        "Charakteristische Länge des elastischen Teils, 1/β",
    ],
    [
        "characteristic length of the elastic part",
        "charakteristická délka pružné části",
        "charakteristische Länge des elastischen Teils",
    ],
    [
        "displacement where sliding begins",
        "posun, při kterém začíná prokluz",
        "Verschiebung, bei der das Gleiten beginnt",
    ],
    [
        "Force at which sliding begins",
        "Síla, při které začíná prokluz",
        "Kraft, bei der das Gleiten beginnt",
    ],
    [
        "force at which sliding begins",
        "síla, při které začíná prokluz",
        "Kraft, bei der das Gleiten beginnt",
    ],
    [
        "Breathing length without sliding, to where 99 % of the force acts",
        "Délka dýchajícího konce bez prokluzu, až kde působí 99 % síly",
        "Atmungslänge ohne Gleiten, bis dahin, wo 99 % der Kraft wirken",
    ],
    [
        "Movement of a free end without sliding",
        "Posun volného konce bez prokluzu",
        "Bewegung eines freien Endes ohne Gleiten",
    ],
    [
        "Length on which the rail slides",
        "Délka, na které kolejnice prokluzuje",
        "Länge, auf der die Schiene gleitet",
    ],
    [
        "length on which the rail slides",
        "délka, na které kolejnice prokluzuje",
        "Länge, auf der die Schiene gleitet",
    ],
    [
        "Movement of a free end with sliding",
        "Posun volného konce s prokluzem",
        "Bewegung eines freien Endes mit Gleiten",
    ],
    [
        "Breathing length with sliding, to where 99 % of the force acts",
        "Délka dýchajícího konce s prokluzem, až kde působí 99 % síly",
        "Atmungslänge mit Gleiten, bis dahin, wo 99 % der Kraft wirken",
    ],
    [
        "Breathing length, where 99 % of the force is reached while the rail still slides",
        "Délka dýchajícího konce, když se 99 % síly dosáhne ještě v prokluzu",
        "Atmungslänge, wenn 99 % der Kraft noch im Gleiten erreicht werden",
    ],
    ["Gap after a rail break", "Mezera po lomu kolejnice", "Bruchlücke"],
    [
        "movement of a free end at the lowest temperature",
        "posun volného konce při nejnižší teplotě",
        "Bewegung eines freien Endes bei der tiefsten Temperatur",
    ],
    [
        "greater breathing length of the two temperatures",
        "větší délka dýchajícího konce z obou teplot",
        "größere Atmungslänge der beiden Temperaturen",
    ],
    [
        "greater movement of a free end of the two temperatures",
        "větší posun volného konce z obou teplot",
        "größere Bewegung eines freien Endes der beiden Temperaturen",
    ],
    // ---------------------------------------------------------------------------------------------------- places
    ["Layer {} from below", "{}. vrstva zdola", "{}. Schicht von unten"],
    [
        "At the lowest rail temperature (index c)",
        "Při nejnižší teplotě kolejnice (index c)",
        "Bei der tiefsten Schienentemperatur (Index c)",
    ],
    [
        "At the highest rail temperature (index h)",
        "Při nejvyšší teplotě kolejnice (index h)",
        "Bei der höchsten Schienentemperatur (Index h)",
    ],
    // --------------------------------------------------------------------------------------------------- results
    [
        "Equivalent deformation modulus on top of {}",
        "Ekvivalentní modul přetvárnosti na vrstvě {}",
        "Äquivalenter Verformungsmodul auf {}",
    ],
    [
        "Equivalent deformation modulus on top of layer {} from below",
        "Ekvivalentní modul přetvárnosti na {}. vrstvě zdola",
        "Äquivalenter Verformungsmodul auf der {}. Schicht von unten",
    ],
    [
        "Equivalent deformation modulus on the formation",
        "Ekvivalentní modul přetvárnosti na pláni tělesa železničního spodku",
        "Äquivalenter Verformungsmodul auf dem Planum",
    ],
    [
        "Equivalent deformation modulus on the subgrade surface",
        "Ekvivalentní modul přetvárnosti na zemní pláni",
        "Äquivalenter Verformungsmodul auf dem Erdplanum",
    ],
    [
        "Equivalent deformation modulus on the underside of the base layer",
        "Ekvivalentní modul přetvárnosti na subpláni",
        "Äquivalenter Verformungsmodul unter der Tragschicht",
    ],
    ["Formation", "Pláň tělesa železničního spodku", "Planum"],
    ["Subgrade surface", "Zemní pláň", "Erdplanum"],
    ["Underside of the base layer", "Subpláň", "Erdplanumsunterfläche"],
    ["Greatest deflection of the rail", "Největší průhyb kolejnice", "Größte Durchbiegung der Schiene"],
    [
        "Greatest uplift of the rail beside the wheels",
        "Největší nadzdvižení kolejnice vedle kol",
        "Größte Abhebung der Schiene neben den Rädern",
    ],
    [
        "Greatest bending moment with tension in the rail foot",
        "Největší ohybový moment s tahem v patě kolejnice",
        "Größtes Biegemoment mit Zug im Schienenfuß",
    ],
    [
        "Greatest bending moment with tension in the rail head",
        "Největší ohybový moment s tahem v hlavě kolejnice",
        "Größtes Biegemoment mit Zug im Schienenkopf",
    ],
    ["Bending stress in the rail foot", "Ohybové napětí v patě kolejnice", "Biegespannung im Schienenfuß"],
    ["Bending stress in the rail head", "Ohybové napětí v hlavě kolejnice", "Biegespannung im Schienenkopf"],
    [
        "Greatest load of a sleeper from one rail",
        "Největší zatížení pražce od jednoho kolejnicového pásu",
        "Größte Belastung einer Schwelle durch eine Schiene",
    ],
    [
        "Vertical pressure under the ballast",
        "Svislý tlak pod kolejovým ložem",
        "Senkrechter Druck unter dem Schotter",
    ],
    [
        "Track modulus for one rail",
        "Modul podloží pro jeden kolejnicový pás",
        "Gleismodul für eine Schiene",
    ],
    [
        "Dynamic factor for rail and sleeper",
        "Dynamický součinitel pro kolejnici a pražec",
        "Dynamischer Faktor für Schiene und Schwelle",
    ],
    [
        "Dynamic factor for the pressure on the ballast",
        "Dynamický součinitel pro tlak na kolejové lože",
        "Dynamischer Faktor für den Druck auf den Schotter",
    ],
    [
        "Dynamic factor for the pressure under the ballast",
        "Dynamický součinitel pro tlak pod kolejovým ložem",
        "Dynamischer Faktor für den Druck unter dem Schotter",
    ],
    ["Neutral temperature", "Neutrální teplota", "Neutraltemperatur"],
    [
        "Greatest tensile thermal force in one rail",
        "Největší tahová síla od teploty v jedné kolejnici",
        "Größte Zugkraft aus Temperatur in einer Schiene",
    ],
    [
        "Greatest compressive thermal force in one rail",
        "Největší tlaková síla od teploty v jedné kolejnici",
        "Größte Druckkraft aus Temperatur in einer Schiene",
    ],
    [
        "Greatest tensile thermal stress",
        "Největší tahové napětí od teploty",
        "Größte Zugspannung aus Temperatur",
    ],
    [
        "Greatest compressive thermal stress",
        "Největší tlakové napětí od teploty",
        "Größte Druckspannung aus Temperatur",
    ],
    [
        "Breathing length at a free end",
        "Délka dýchajícího konce",
        "Atmungslänge an einem freien Ende",
    ],
    [
        "Greatest movement of a free end",
        "Největší posun volného konce",
        "Größte Bewegung eines freien Endes",
    ],
    [
        "Gap after a rail break at the lowest temperature",
        "Mezera po lomu kolejnice při nejnižší teplotě",
        "Bruchlücke bei der tiefsten Temperatur",
    ],
    // ----------------------------------------------------------------------------------------------------- notes
    [
        "For comparison, the exact elastic solution (layered_elastic, Poisson's ratio {}) gives {}.",
        "Pro srovnání: přesné pružné řešení (layered_elastic, Poissonovo číslo {}) dává {}.",
        "Zum Vergleich: Die genaue elastische Lösung (layered_elastic, Querdehnzahl {}) ergibt {}.",
    ],
    [
        "The moduli are those of the input: whether the ground and the compacted layers reach them must be shown by tests on \
         site. Frost, water and settlement over time are not covered.",
        "Moduly jsou ze zadání: zda jich zemina a zhutněné vrstvy dosahují, musí ukázat zkoušky na stavbě. Mráz, voda a \
         sedání v čase nejsou zahrnuty.",
        "Die Moduln stammen aus der Eingabe: Ob der Boden und die verdichteten Schichten sie erreichen, müssen Versuche auf \
         der Baustelle zeigen. Frost, Wasser und Setzungen mit der Zeit sind nicht erfasst.",
    ],
    [
        "The support is taken as evenly spread. On separate sleepers the moment is up to 3 %, 6 % and 9 % greater at a spacing \
         of 0.6, 0.8 and 1.0 characteristic lengths, when a wheel stands midway between two sleepers; here the spacing is \
         {}.",
        "Podepření se bere jako rovnoměrně rozložené. Na jednotlivých pražcích je moment až o 3 %, 6 % a 9 % větší při \
         vzdálenosti 0,6, 0,8 a 1,0 charakteristické délky, když kolo stojí uprostřed mezi dvěma pražci; zde je \
         vzdálenost {}.",
        "Die Lagerung wird als gleichmäßig verteilt angenommen. Auf einzelnen Schwellen ist das Moment bis zu 3 %, 6 % und \
         9 % größer bei einem Abstand von 0,6, 0,8 und 1,0 charakteristischen Längen, wenn ein Rad in der Mitte zwischen \
         zwei Schwellen steht; hier beträgt der Abstand {}.",
    ],
    [
        "The stresses are from vertical bending only: thermal stress, residual stress, lateral bending and the contact of wheel \
         and rail are not added.",
        "Napětí jsou jen od svislého ohybu: napětí od teploty, zbytkové napětí, příčný ohyb a styk kola s kolejnicí nejsou \
         přičteny.",
        "Die Spannungen stammen nur aus der senkrechten Biegung: Temperaturspannung, Eigenspannung, seitliche Biegung und \
         der Kontakt von Rad und Schiene sind nicht addiert.",
    ],
    [
        "The compressive force says nothing about buckling: the lateral stability of the track is not calculated.",
        "Tlaková síla neříká nic o vybočení: příčná stabilita koleje se nepočítá.",
        "Die Druckkraft sagt nichts über das Ausknicken: Die Lagestabilität des Gleises wird nicht berechnet.",
    ],
    [
        "The rail is shorter than four breathing lengths, so the gap after a break is at most the one given.",
        "Kolejnice je kratší než čtyři délky dýchajícího konce, takže mezera po lomu je nejvýše uvedená.",
        "Die Schiene ist kürzer als vier Atmungslängen, daher ist die Bruchlücke höchstens die angegebene.",
    ],
    [
        "Kept only with the approximate method: the exact elastic solution (layered_elastic) does not keep this limit.",
        "Dodrženo jen přibližnou metodou: přesné pružné řešení (layered_elastic) tuto mez nedodrží.",
        "Nur mit dem Näherungsverfahren eingehalten: Die genaue elastische Lösung (layered_elastic) hält diesen Grenzwert nicht \
         ein.",
    ],
    // -------------------------------------------------------------------------------------------------- refusals
    [
        "{} is outside the valid range {} to {} ({})",
        "{} leží mimo platný rozsah {} až {} ({})",
        "{} liegt außerhalb des gültigen Bereichs {} bis {} ({})",
    ],
    [
        "the program's own bound against slips, from no source",
        "vlastní mez programu proti překlepům, bez zdroje",
        "eigene Grenze des Programms gegen Tippfehler, ohne Quelle",
    ],
    [
        "elastic material that is not auxetic",
        "pružný materiál, který není auxetický",
        "elastisches Material, das nicht auxetisch ist",
    ],
    [
        "around the factors in the sources: 0.83 and 0.9 in EN 16432-2, 0.9 in Esveld, 1.0 without a factor",
        "kolem součinitelů ve zdrojích: 0,83 a 0,9 v EN 16432-2, 0,9 u Esvelda, 1,0 bez součinitele",
        "um die Faktoren in den Quellen: 0,83 und 0,9 in EN 16432-2, 0,9 bei Esveld, 1,0 ohne Faktor",
    ],
    [
        "from the least to the greatest angle in the sources of load_spread",
        "od nejmenšího po největší úhel ve zdrojích této metody",
        "vom kleinsten bis zum größten Winkel in den Quellen dieses Verfahrens",
    ],
    ["range of the source", "rozsah zdroje", "Bereich der Quelle"],
    [
        "{} layers given; 1 to {} are accepted",
        "zadáno vrstev: {}; přijímá se 1 až {}",
        "{} Schichten gegeben; angenommen werden 1 bis {}",
    ],
    [
        "{} MPa is below the equivalent modulus of {} MPa under the layer, where {} does not hold; layered_elastic accepts \
         such a layer",
        "{} MPa je méně než ekvivalentní modul {} MPa pod vrstvou, kde metoda {} neplatí; přesné řešení \
         (layered_elastic) takovou vrstvu přijímá",
        "{} MPa liegt unter dem äquivalenten Modul von {} MPa unter der Schicht, wo {} nicht gilt; die genaue Lösung \
         (layered_elastic) nimmt eine solche Schicht an",
    ],
    [
        "the layer is {} plate diameters thick; ivanov holds up to {}. Use layered_elastic or odemark",
        "vrstva je tlustá {} průměru desky; ivanov platí do {}. Použijte layered_elastic nebo odemark",
        "die Schicht ist {} Plattendurchmesser dick; ivanov gilt bis {}. Verwenden Sie layered_elastic oder odemark",
    ],
    [
        "ivanov gives {} MPa, more than the layer's own {} MPa, so it does not hold for this thick a layer. Use \
         layered_elastic or odemark",
        "ivanov dává {} MPa, více než vlastních {} MPa vrstvy, takže pro tak tlustou vrstvu neplatí. Použijte \
         layered_elastic nebo odemark",
        "ivanov ergibt {} MPa, mehr als die eigenen {} MPa der Schicht, und gilt daher für eine so dicke Schicht nicht. \
         Verwenden Sie layered_elastic oder odemark",
    ],
    [
        "the sleepers would overlap: wider than sleeper_spacing",
        "pražce by se překrývaly: plocha je širší než rozdělení pražců",
        "die Schwellen würden sich überlappen: breiter als der Schwellenabstand",
    ],
    [
        "the loaded areas of the two rails would overlap: longer than rail_distance",
        "zatížené plochy obou kolejnic by se překrývaly: plocha je delší než vzdálenost kolejnic",
        "die Lastflächen beider Schienen würden sich überlappen: länger als der Schienenabstand",
    ],
    [
        "{} wheels given; 1 to {} are accepted",
        "zadáno kol: {}; přijímá se 1 až {}",
        "{} Räder gegeben; angenommen werden 1 bis {}",
    ],
    [
        "the spacing is {} times the characteristic length of {} m; evenly spread support holds up to {}",
        "vzdálenost je {} násobek charakteristické délky {} m; rovnoměrně rozložené podepření platí do {}",
        "der Abstand ist das {}-Fache der charakteristischen Länge von {} m; gleichmäßig verteilte Lagerung gilt bis {}",
    ],
    [
        "it is above highest_temperature",
        "je vyšší než nejvyšší teplota",
        "sie liegt über der höchsten Temperatur",
    ],
    [
        "{} m is shorter than two breathing lengths of {} m, so no part of the rail is fully restrained and the formulas do \
         not hold",
        "{} m je méně než dvě délky dýchajícího konce po {} m, takže žádná část kolejnice není plně sevřená a vzorce \
         neplatí",
        "{} m ist kürzer als zwei Atmungslängen von {} m, daher ist kein Teil der Schiene vollständig festgehalten und die \
         Formeln gelten nicht",
    ],
    [
        "\"{}\" is not a result of this element; it has {}",
        "„{}“ není výsledek tohoto prvku; má {}",
        "„{}“ ist kein Ergebnis dieses Elements; es hat {}",
    ],
    [
        "\"{}\" cannot have a limit, because a share of it has no meaning",
        "„{}“ nemůže mít mez, protože podíl z něj nemá smysl",
        "„{}“ kann keinen Grenzwert haben, weil ein Anteil davon keinen Sinn ergibt",
    ],
    [
        "the limit {} {} must be above zero",
        "mez {} {} musí být větší než nula",
        "der Grenzwert {} {} muss über null liegen",
    ],
    // ------------------------------------------------------------------------------------- the sheet as a document
    [
        "These results must be checked by a qualified person before they are used. The program does not replace the judgement of \
         an engineer or the standards that apply to the project.",
        "Tyto výsledky musí před použitím zkontrolovat kvalifikovaná osoba. Program nenahrazuje úsudek inženýra ani normy, \
         které pro projekt platí.",
        "Diese Ergebnisse müssen vor ihrer Verwendung von einer Fachperson geprüft werden. Das Programm ersetzt weder das \
         Urteil eines Ingenieurs noch die Normen, die für das Projekt gelten.",
    ],
    ["Calculation sheet", "Výpočetní list", "Berechnungsblatt"],
    ["Without a name", "Bez názvu", "Ohne Namen"],
    [
        "Every formula stands here as the program calculates it: the function and what is shown are made of the same text. Shown \
         values are rounded; the calculation uses all their digits.",
        "Každý vzorec je zde tak, jak jej program počítá: funkce i to, co je zobrazeno, vznikají ze stejného textu. Zobrazené \
         hodnoty jsou zaokrouhlené; výpočet používá všechny jejich číslice.",
        "Jede Formel steht hier so, wie das Programm sie rechnet: Die Funktion und das Gezeigte entstehen aus demselben Text. \
         Gezeigte Werte sind gerundet; die Rechnung verwendet alle ihre Ziffern.",
    ],
    ["Substructure layers", "Konstrukční a podkladní vrstvy", "Schichten des Unterbaus"],
    ["Rail, sleeper and ballast", "Kolejnice, pražec a kolejové lože", "Schiene, Schwelle und Schotter"],
    ["Continuous welded rail", "Bezstyková kolej", "Lückenloses Gleis"],
    ["No limits are given.", "Nejsou zadány žádné meze.", "Es sind keine Grenzwerte gegeben."],
    ["Result", "Výsledek", "Ergebnis"],
    ["Results", "Výsledky", "Ergebnisse"],
    ["Value", "Hodnota", "Wert"],
    ["Limit", "Mez", "Grenzwert"],
    ["Used", "Využití", "Ausnutzung"],
    ["Outcome", "Posouzení", "Nachweis"],
    ["Source of the limit", "Zdroj meze", "Quelle des Grenzwerts"],
    ["kept", "dodrženo", "eingehalten"],
    ["NOT KEPT", "NEDODRŽENO", "NICHT EINGEHALTEN"],
    ["not given", "neuveden", "nicht angegeben"],
    ["Given values", "Zadané hodnoty", "Gegebene Werte"],
    ["Symbol", "Značka", "Formelzeichen"],
    ["Meaning", "Význam", "Bedeutung"],
    ["Steps", "Kroky výpočtu", "Rechenschritte"],
    ["Methods", "Metody", "Verfahren"],
    ["Source:", "Zdroj:", "Quelle:"],
    ["Valid for:", "Platí pro:", "Gültig für:"],
    [
        "{} smaller terms are not shown; their sum is {}.",
        "Menších členů, které nejsou zobrazeny: {}; jejich součet je {}.",
        "{} kleinere Glieder sind nicht gezeigt; ihre Summe ist {}.",
    ],
    [
        "The shown formula does not give this number. Please report this as a fault and do not use the result.",
        "Zobrazený vzorec toto číslo nedává. Nahlaste to prosím jako chybu a výsledek nepoužívejte.",
        "Die gezeigte Formel ergibt diese Zahl nicht. Bitte melden Sie das als Fehler und verwenden Sie das Ergebnis nicht.",
    ],
    [
        "Each formula was worked out once more from the text that is shown here. All numbers came out the same to the last bit.",
        "Každý vzorec byl ještě jednou vypočten z textu, který je zde zobrazen. Všechna čísla vyšla stejně do posledního bitu.",
        "Jede Formel wurde noch einmal aus dem hier gezeigten Text berechnet. Alle Zahlen kamen bis auf das letzte Bit gleich \
         heraus.",
    ],
    ["Not covered", "Co není zahrnuto", "Nicht erfasst"],
    [
        "Lateral stability of the welded rail, rail on bridges, frost, drainage, fatigue, settlement over time and the bearing \
         capacity of the ground are not calculated. The limits are the user's input; the program does not check that they are \
         the right ones.",
        "Příčná stabilita bezstykové koleje, kolejnice na mostech, promrzání, odvodnění, únava, sedání v čase a únosnost zeminy se \
         nepočítají. Meze zadává uživatel; program nekontroluje, zda jsou správné.",
        "Lagestabilität des lückenlosen Gleises, Gleis auf Brücken, Frost, Entwässerung, Ermüdung, Setzungen mit der Zeit \
         und die Tragfähigkeit des Bodens werden nicht berechnet. Die Grenzwerte gibt der Benutzer ein; das Programm prüft \
         nicht, ob es die richtigen sind.",
    ],
    ["Calculation {}", "Výpočet {}", "Berechnung {}"],
    ["Saved as {}, SHA-256 {}", "Uloženo jako {}, SHA-256 {}", "Gespeichert als {}, SHA-256 {}"],
    ["Project {}, revision {}", "Projekt {}, revize {}", "Projekt {}, Revision {}"],
    ["Made from {}, SHA-256 {}", "Vytvořeno z {}, SHA-256 {}", "Erstellt aus {}, SHA-256 {}"],
    ["Fingerprint of the input: {}", "Otisk vstupu: {}", "Fingerabdruck der Eingabe: {}"],
    ["Calculated with COYPU Designer {}", "Vypočteno programem COYPU Designer {}", "Berechnet mit COYPU Designer {}"],
    [
        "Element {} on alignment {}, station {} m to {} m",
        "Prvek {} na trase {}, staničení {} m až {} m",
        "Element {} auf Achse {}, Station {} m bis {} m",
    ],
    // ------------------------------------------------------------------------------------ what a file can lack
    ["this is not valid JSON: {}", "toto není platný JSON: {}", "das ist kein gültiges JSON: {}"],
    [
        "\"{}\" given where \"{}\" is expected",
        "je zde „{}“, očekává se „{}“",
        "„{}“ steht hier, erwartet wird „{}“",
    ],
    [
        "missing; a document of this kind has \"{}\" here",
        "chybí; dokument tohoto druhu zde má „{}“",
        "fehlt; ein Dokument dieser Art hat hier „{}“",
    ],
    [
        "this program reads version {}, the document has {}",
        "tento program čte verzi {}, dokument má {}",
        "dieses Programm liest Version {}, das Dokument hat {}",
    ],
    ["missing", "chybí", "fehlt"],
    [
        "null is not accepted; leave the field out",
        "null se nepřijímá; pole vynechte",
        "null wird nicht angenommen; lassen Sie das Feld weg",
    ],
    [
        "{} is not accepted here; use {}",
        "{} se zde nepřijímá; použijte {}",
        "{} wird hier nicht angenommen; verwenden Sie {}",
    ],
    ["an object is expected here", "zde se očekává objekt", "hier wird ein Objekt erwartet"],
    ["a list is expected here", "zde se očekává seznam", "hier wird eine Liste erwartet"],
    ["a number is expected here", "zde se očekává číslo", "hier wird eine Zahl erwartet"],
    ["a text is expected here", "zde se očekává text", "hier wird ein Text erwartet"],
    [
        "this field is not known here; known are {}",
        "toto pole zde není známé; známá jsou {}",
        "dieses Feld ist hier nicht bekannt; bekannt sind {}",
    ],
    ["{} entries; up to {} are accepted", "položek: {}; přijímá se nejvýše {}", "{} Einträge; höchstens {} werden angenommen"],
    [
        "{} characters; up to {} are accepted",
        "znaků: {}; přijímá se nejvýše {}",
        "{} Zeichen; höchstens {} werden angenommen",
    ],
    ["{} files given; up to {} are accepted", "souborů: {}; přijímá se nejvýše {}", "{} Dateien gegeben; höchstens {} werden angenommen"],
    ["{} limits given; up to {} are accepted", "mezí: {}; přijímá se nejvýše {}", "{} Grenzwerte gegeben; höchstens {} werden angenommen"],
    [
        "the stations {} m to {} m are refused: the first must be below the last, and both within ±{} m",
        "staničení {} m až {} m se nepřijímá: první musí být menší než poslední a obě v mezích ±{} m",
        "die Stationen {} m bis {} m werden abgelehnt: Die erste muss unter der letzten liegen, und beide innerhalb ±{} m",
    ],
    [
        "the name of a file without its folder is expected",
        "očekává se název souboru bez složky",
        "der Name einer Datei ohne ihren Ordner wird erwartet",
    ],
    [
        "a SHA-256 is 64 lowercase hexadecimal characters",
        "SHA-256 má 64 malých šestnáctkových znaků",
        "ein SHA-256 hat 64 kleine Hexadezimalzeichen",
    ],
    [
        "nothing to calculate: give substructure, track or welded_rail",
        "není co počítat: zadejte substructure, track nebo welded_rail",
        "nichts zu berechnen: geben Sie substructure, track oder welded_rail an",
    ],
    [
        "a key begins with a letter and has at most 40 of a-z, 0-9 and _",
        "klíč začíná písmenem a má nejvýše 40 znaků a-z, 0-9 a _",
        "ein Schlüssel beginnt mit einem Buchstaben und hat höchstens 40 Zeichen aus a-z, 0-9 und _",
    ],
    ["an earlier layer has the same key", "dřívější vrstva má stejný klíč", "eine frühere Schicht hat denselben Schlüssel"],
    [
        "an earlier limit has the same result and kind",
        "dřívější mez má stejný výsledek a druh",
        "ein früherer Grenzwert hat dasselbe Ergebnis und dieselbe Art",
    ],
    [
        "an earlier element has the same id and the same station range",
        "dřívější prvek má stejné id a stejný rozsah staničení",
        "ein früheres Element hat dieselbe Id und denselben Stationsbereich",
    ],
    [
        "an element of Builder needs the project that it belongs to",
        "prvek z programu Builder potřebuje projekt, ke kterému patří",
        "ein Element aus Builder braucht das Projekt, zu dem es gehört",
    ],
    [
        "an id is a UUID in lowercase with its dashes",
        "id je UUID malými písmeny s pomlčkami",
        "eine Id ist eine UUID in Kleinbuchstaben mit ihren Strichen",
    ],
    ["a name is needed", "je potřeba název", "ein Name wird gebraucht"],
    [
        "no part of this calculation belongs to an element of COYPU Builder; read an input document of Builder first",
        "žádná část tohoto výpočtu nepatří k prvku z programu COYPU Builder; nejprve načtěte vstupní dokument z Builderu",
        "kein Teil dieser Berechnung gehört zu einem Element von COYPU Builder; lesen Sie zuerst ein Eingabedokument von \
         Builder ein",
    ],
    // ------------------------------------------------------------------------------------------------- the examples
    [
        "chosen here, to work out by head",
        "zvoleno zde, k výpočtu z hlavy",
        "hier gewählt, zum Kopfrechnen",
    ],
    ["agrees", "souhlasí", "stimmt überein"],
    ["DOES NOT AGREE", "NESOUHLASÍ", "STIMMT NICHT ÜBEREIN"],
    [
        "{} of {} examples give their known results.",
        "Příklady, které dávají své známé výsledky: {} z {}.",
        "{} von {} Beispielen ergeben ihre bekannten Ergebnisse.",
    ],
];
