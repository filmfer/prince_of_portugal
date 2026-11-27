//! The missions. Each room is drawn as 3 rows of 16 cells (see the legend in level.rs).
use crate::level::EnemyKind::{Boss, Captain, Guard};
use crate::level::ItemKind::*;
use crate::level::Theme::*;
use crate::level::*;

/// Mission 1: Castelo de Guimarães, June 1128.
///   y0: Muralha Oeste | Adarve        | Torre de Menagem  | Porta do Castelo
///   y1: Torre Velha   | Armaria       | Capela            | Grande Salão
///   y2: Masmorra      | Corredor      | Sala da Espada    | Portão de Ferro
pub fn guimaraes() -> Level {
    let rooms = vec![
        room("MASMORRA", Dungeon, 0, 2, ["################", "#___t____  _____", "#__t___________#"]),
        room("CORREDOR DAS GRADES", Dungeon, 1, 2, ["################", "___^____~___  __", "#_____t______P__"]),
        room("SALA DA ESPADA", Dungeon, 2, 2, ["###### ____p ###", "__ _____________", "______t________#"]),
        room("PORTÃO DE FERRO", Dungeon, 3, 2, ["########  ______", "____|___________", "################"]),
        room("TORRE VELHA", Hall, 0, 1, ["#______ ________", "#___t___________", "################"]),
        room("ARMARIA", Hall, 1, 1, ["################", "___ ____~~______", "#___t___________"]),
        room("CAPELA", Hall, 2, 1, ["################", "_____t______  ##", "____^^____~_____"]),
        room("GRANDE SALÃO", Hall, 3, 1, ["################", "################", "_P___t___P___ __"]),
        room("MURALHA OESTE", Rampart, 0, 0, ["                ", "#___ ___________", "#__ ____t_______"]),
        room("ADARVE", Rampart, 1, 0, ["                ", "_____^^____L____", "_______t_______#"]),
        room("TORRE DE MENAGEM", Keep, 2, 0, ["################", "_P____t____P____", "################"]),
        room("PORTA DO CASTELO", Keep, 3, 0, ["################", "_____t______D___", "################"]),
    ];
    Level {
        title: "GUIMARÃES 1128",
        subtitle: "O PRIMEIRO CASTELO",
        briefing: "GUIMARÃES, JUNE 1128.\n\n\
COUNT FERNÃO PERES DE TRAVA RULES THE COUNTY OF PORTUCALE AND HIS MEN HOLD THE CASTLE OF GUIMARÃES. \
THEY HAVE THROWN YOU, YOUNG AFONSO HENRIQUES, INTO THE DUNGEON.\n\n\
RECOVER YOUR SWORD, FIND THE KEY OF THE KEEP, TAKE THE BANNER OF PORTUGAL AND DEFEAT TRAVA. \
THEN THE CASTLE GATE WILL OPEN... AND A KINGDOM WILL BE BORN.",
        intro: "FIND YOUR SWORD, AFONSO!",
        victory: ["24 JUNE 1128 - SÃO MAMEDE", "THE COUNTY BECOMES A KINGDOM."],
        boss_name: "COUNT TRAVA",
        faction: Faction::Galicia,
        rooms,
        items: vec![
            item(0, 2, 1, Potion),
            item(2, 9, 0, Sword),
            item(5, 1, 2, Key),
            item(6, 1, 2, Potion),
            item(4, 13, 0, LifePotion),
            item(8, 2, 1, Banner),
            item(9, 13, 2, Potion),
        ],
        spawns: vec![
            spawn(7, 5, 2, Guard),
            spawn(6, 8, 1, Guard),
            spawn(4, 10, 1, Captain),
            spawn(8, 12, 2, Guard),
            spawn(9, 10, 2, Guard),
            spawn(10, 11, 1, Boss),
        ],
        links: vec![PlateLink { room: 2, col: 11, row: 0, gate_room: 3, gate_col: 4, gate_row: 1 }],
        start: (0, 3, 2),
        start_sword: false,
        tasks: vec![
            task("RECOVER YOUR SWORD", Req::Item(Sword)),
            task("FIND THE KEY OF THE KEEP", Req::Item(Key)),
            task("TAKE THE BANNER OF PORTUGAL", Req::Item(Banner)),
            task("DEFEAT COUNT FERNÃO PERES DE TRAVA", Req::Boss),
            task("LEAVE BY THE CASTLE GATE", Req::Exit),
        ],
        allies: vec![],
        boss_scale: 1.0,
        storm: false,
    }
}

/// Mission 2: the siege of Lisbon, 1147.
///   y0: Torre de Ulisses | Palácio do Alcaide | Pátio dos Laranjais | Adarve do Castelo
///   y1: Porta M. Moniz   | Rua da Alfama      | Cisterna            | Muralha de São Jorge
pub fn lisboa() -> Level {
    let rooms = vec![
        room("PORTA DE MARTIM MONIZ", CityWall, 0, 1, ["                ", "                ", "#__P_______P____"]),
        room("RUA DA ALFAMA", Moorish, 1, 1, ["################", "######_____ ####", "____^^____ _____"]),
        room("CISTERNA DOS MOUROS", Dungeon, 2, 1, ["################", "#___t___ ___~___", "______t_________"]),
        room("MURALHA DE SÃO JORGE", CityWall, 3, 1, ["######___ ______", "__ _____________", "_______t_______#"]),
        room("ADARVE DO CASTELO", Rampart, 3, 0, ["                ", "         _____  ", "____________ __#"]),
        room("PÁTIO DOS LARANJAIS", Moorish, 2, 0, ["################", "                ", "___P___L___P____"]),
        room("PALÁCIO DO ALCAIDE", Moorish, 1, 0, ["################", "                ", "_P____t____P____"]),
        room("TORRE DE ULISSES", Rampart, 0, 0, ["                ", "#___ ______     ", "#__D____________"]),
    ];
    Level {
        title: "LISBOA 1147",
        subtitle: "O GRANDE CERCO",
        briefing: "LISBOA, OCTOBER 1147.\n\n\
FOR MONTHS YOUR ARMY AND THE CRUSADERS FROM THE NORTH HAVE BESIEGED THE CITY. \
TONIGHT THE KNIGHT MARTIM MONIZ HOLDS A GATE OPEN WITH HIS OWN BODY.\n\n\
GET THROUGH THE ALFAMA AND THE CISTERNS, FIND THE KEY OF THE ALCÁÇOVA, DEFEAT THE ALCAIDE \
AND RAISE YOUR BANNER OVER THE CASTLE OF SÃO JORGE.",
        intro: "MARTIM MONIZ HOLDS THE GATE! GO!",
        victory: ["25 OCTOBER 1147", "LISBOA IS TAKEN. THE TAGUS IS YOURS."],
        boss_name: "THE ALCAIDE",
        faction: Faction::Lisbon,
        rooms,
        items: vec![
            item(1, 7, 1, Potion),
            item(2, 2, 1, Key),
            item(3, 3, 2, Potion),
            item(4, 11, 1, LifePotion),
            item(7, 2, 1, Banner),
        ],
        spawns: vec![
            spawn(0, 12, 2, Guard),
            spawn(1, 13, 2, Guard),
            spawn(2, 10, 1, Guard),
            spawn(3, 11, 1, Captain),
            spawn(4, 5, 2, Guard),
            spawn(5, 3, 2, Guard),
            spawn(6, 5, 2, Boss),
            spawn(7, 8, 1, Captain),
        ],
        links: vec![],
        start: (0, 2, 2),
        start_sword: true,
        tasks: vec![
            task("FIND THE KEY OF THE ALCÁÇOVA", Req::Item(Key)),
            task("DEFEAT THE ALCAIDE OF LISBOA", Req::Boss),
            task("RAISE THE BANNER OVER THE CASTLE", Req::Item(Banner)),
            task("REACH THE GATE OF THE TOWER", Req::Exit),
        ],
        allies: vec![],
        boss_scale: 1.0,
        storm: false,
    }
}

/// Mission 3: mutiny aboard the caravel.
///   y0 (deck): Castelo de Proa | Convés Principal | Mastro Grande | Tombadilho
///   y1 (hold): Paiol           | Porão de Carga   | Camarata      | Câmara do Piloto
pub fn caravela() -> Level {
    let rooms = vec![
        room("PAIOL", ShipHold, 0, 1, ["################", "#__b___ ___t____", "#__b____________"]),
        room("PORÃO DE CARGA", ShipHold, 1, 1, ["################", "__~~___b___ ____", "____b___^^______"]),
        room("CAMARATA", ShipHold, 2, 1, ["################", "_____t____ _____", "___b____b_____P_"]),
        room("CÂMARA DO PILOTO", ShipHold, 3, 1, ["#####_____ ____#", "____t________ _#", "_______b_______#"]),
        room("TOMBADILHO", ShipDeck, 3, 0, ["                ", "        ____D__#", "_____ _________#"]),
        room("MASTRO GRANDE", ShipDeck, 2, 0, ["      ____      ", "    ___  ___    ", "_______P________"]),
        room("CONVÉS PRINCIPAL", ShipDeck, 1, 0, ["                ", "                ", "__P_____b____P__"]),
        room("CASTELO DE PROA", ShipDeck, 0, 0, ["                ", "#_______        ", "#_______________"]),
    ];
    Level {
        title: "A CARAVELA",
        subtitle: "MOTIM A BORDO",
        briefing: "THE OPEN ATLANTIC, SOUTH OF THE CANARIES.\n\n\
A LEGEND SAYS THE FIRST KING SAILS AGAIN WHEN PORTUGAL NEEDS HIM. \
BUT THE BOATSWAIN HAS STIRRED THE CREW TO MUTINY AND LOCKED YOU IN THE POWDER ROOM.\n\n\
RECOVER THE PILOT'S ASTROLABE AND THE SECRET NAUTICAL CHART, DEFEAT THE TRAITOR \
AND TAKE BACK THE HELM BEFORE THE SHIP IS LOST.",
        intro: "MUTINY! TAKE BACK THE CARAVEL!",
        victory: ["THE MUTINY IS CRUSHED", "SET COURSE FOR THE AFRICAN COAST."],
        boss_name: "THE BOATSWAIN",
        faction: Faction::Mutineers,
        rooms,
        items: vec![
            item(0, 2, 1, Potion),
            item(2, 13, 1, Potion),
            item(3, 8, 0, Astrolabe),
            item(5, 8, 0, LifePotion),
            item(7, 2, 1, Chart),
        ],
        spawns: vec![
            spawn(1, 12, 2, Guard),
            spawn(2, 3, 1, Guard),
            spawn(2, 6, 2, Guard),
            spawn(3, 6, 1, Captain),
            spawn(5, 11, 2, Guard),
            spawn(6, 6, 2, Boss),
            spawn(7, 4, 2, Captain),
        ],
        links: vec![],
        start: (0, 1, 2),
        start_sword: true,
        tasks: vec![
            task("RECOVER THE PILOT'S ASTROLABE", Req::Item(Astrolabe)),
            task("FIND THE SECRET NAUTICAL CHART", Req::Item(Chart)),
            task("DEFEAT THE TRAITOR BOATSWAIN", Req::Boss),
            task("RETURN TO THE HELM", Req::Exit),
        ],
        allies: vec![],
        boss_scale: 1.0,
        storm: false,
    }
}

/// Mission 4: Ceuta, August 1415. A climb up the fortress.
///   y0: Almina                 | Torre do Governador
///   y1: Sala das Colunas       | Tesouro do Governador
///   y2: Salão das Fontes       | Armazéns das Especiarias
///   y3: Praia de Ceuta         | Porta do Mar
pub fn ceuta() -> Level {
    let rooms = vec![
        room("PRAIA DE CEUTA", CityWall, 0, 3, ["                ", "                ", "________________"]),
        room("PORTA DO MAR", CityWall, 1, 3, ["#####___ _______", "#####____ ______", "_______t________"]),
        room("ARMAZÉNS DAS ESPECIARIAS", Moorish, 1, 2, ["################", "                ", "______^___P_ __#"]),
        room("SALÃO DAS FONTES", Moorish, 0, 2, ["#______ _______#", "#____ ____~____#", "#___t___________"]),
        room("SALA DAS COLUNAS", Moorish, 0, 1, ["################", "                ", "__ _____P__L_P__"]),
        room("TESOURO DO GOVERNADOR", Moorish, 1, 1, ["#####__ ________", "#####____ ______", "______t_________"]),
        room("TORRE DO GOVERNADOR", Keep, 1, 0, ["################", "                ", "__________ _____"]),
        room("ALMINA", Rampart, 0, 0, ["                ", "#___ _____      ", "#__D____________"]),
    ];
    Level {
        title: "CEUTA 1415",
        subtitle: "A FORTALEZA DE ÁFRICA",
        briefing: "CEUTA, AUGUST 1415.\n\n\
THE FLEET HAS CROSSED THE STRAIT AND LANDED ON THE BEACH BELOW THE GREAT FORTRESS. \
THE LEGEND OF THE FIRST KING LEADS THE ASSAULT.\n\n\
CLIMB FROM THE SEA GATE TO THE HIGHEST TOWER. FIND THE KEY OF THE INNER GATES, \
SEIZE THE GOVERNOR'S SEAL, DEFEAT HIM AND RAISE THE BANNER ON THE ALMINA TOWER.",
        intro: "CLIMB THE FORTRESS OF CEUTA!",
        victory: ["21 AUGUST 1415", "CEUTA FALLS. THE AGE OF DISCOVERY BEGINS."],
        boss_name: "THE GOVERNOR",
        faction: Faction::Ceuta,
        rooms,
        items: vec![
            item(1, 14, 0, Potion),
            item(2, 1, 2, Key),
            item(3, 12, 0, LifePotion),
            item(4, 1, 2, Potion),
            item(5, 13, 0, Seal),
            item(7, 2, 1, Banner),
        ],
        spawns: vec![
            spawn(0, 12, 2, Guard),
            spawn(1, 12, 1, Guard),
            spawn(2, 4, 2, Captain),
            spawn(3, 12, 1, Guard),
            spawn(4, 6, 2, Guard),
            spawn(5, 13, 1, Captain),
            spawn(6, 4, 2, Boss),
            spawn(7, 9, 2, Guard),
        ],
        links: vec![],
        start: (0, 2, 2),
        start_sword: true,
        tasks: vec![
            task("FIND THE KEY OF THE INNER GATES", Req::Item(Key)),
            task("SEIZE THE GOVERNOR'S SEAL", Req::Item(Seal)),
            task("DEFEAT THE GOVERNOR OF CEUTA", Req::Boss),
            task("RAISE THE BANNER ON THE ALMINA", Req::Item(Banner)),
            task("LEAVE BY THE TOWER GATE", Req::Exit),
        ],
        allies: vec![],
        boss_scale: 1.0,
        storm: false,
    }
}

/// Mission: Tomar, 1190. The Almohads besiege the Templar castle of Master Gualdim Pais.
///   y0: Charola dos Templários | Sacristia          | Sala dos Cavaleiros | Alcáçova
///   y1: Porta do Sol           | Porta de Santiago  | Claustro do Cemitério | Claustro da Lavagem
pub fn tomar() -> Level {
    let rooms = vec![
        room("PORTA DO SOL", CityWall, 0, 1, ["                ", "                ", "#_______________"]),
        room("PORTA DE SANTIAGO", CityWall, 1, 1, ["                ", "                ", "__P__________P__"]),
        room("CLAUSTRO DO CEMITÉRIO", Convent, 2, 1, ["################", "                ", "____^^___ ___P__"]),
        room("CLAUSTRO DA LAVAGEM", Convent, 3, 1, ["#####____ ______", "__ _____t_______", "_____b_________#"]),
        room("ALCÁÇOVA", Rampart, 3, 0, ["                ", "     ____       ", "____________ __#"]),
        room("SALA DOS CAVALEIROS", Convent, 2, 0, ["################", "                ", "__P___t__P___t__"]),
        room("SACRISTIA", Convent, 1, 0, ["################", "#____ ____      ", "_L_____t__w_____"]),
        room("CHAROLA DOS TEMPLÁRIOS", Convent, 0, 0, ["################", "                ", "#__D____P_______"]),
    ];
    Level {
        title: "TOMAR 1190",
        subtitle: "OS CAVALEIROS TEMPLÁRIOS",
        briefing: "TOMAR, JULY 1190.\n\n\
A HUGE ALMOHAD ARMY BESIEGES THE CASTLE OF THE KNIGHTS TEMPLAR. \
MASTER GUALDIM PAIS AND HIS BROTHERS IN WHITE MANTLES HOLD THE GATE OF SANTIAGO.\n\n\
FIGHT AT THEIR SIDE, FIND THE KEY OF THE CHAROLA, SAVE THE TEMPLAR RELIC \
AND DEFEAT THE ALMOHAD COMMANDER BEFORE HE REACHES THE ROUND CHURCH.",
        intro: "TO THE GATE OF SANTIAGO! HELP THE TEMPLARS!",
        victory: ["THE SIEGE OF TOMAR IS BROKEN", "THE CHAROLA AND ITS SECRETS ARE SAFE."],
        boss_name: "THE ALMOHAD COMMANDER",
        faction: Faction::Almohad,
        rooms,
        items: vec![
            item(2, 1, 2, LifePotion),
            item(3, 5, 0, Key),
            item(4, 7, 1, Potion),
            item(5, 4, 2, Potion),
            item(6, 2, 1, Relic),
        ],
        spawns: vec![
            spawn(0, 10, 2, Guard),
            spawn(1, 9, 2, Guard),
            spawn(1, 12, 2, Guard),
            spawn(2, 7, 2, Guard),
            spawn(3, 12, 2, Captain),
            spawn(4, 6, 2, Guard),
            spawn(5, 8, 2, Captain),
            spawn(6, 12, 2, Guard),
            spawn(7, 11, 2, Boss),
        ],
        links: vec![],
        start: (0, 1, 2),
        start_sword: true,
        tasks: vec![
            task("HELP THE TEMPLARS AT THE GATE", Req::ClearRoom(1)),
            task("FIND THE KEY OF THE CHAROLA", Req::Item(Key)),
            task("SAVE THE TEMPLAR RELIC", Req::Item(Relic)),
            task("DEFEAT THE ALMOHAD COMMANDER", Req::Boss),
            task("ENTER THE CHAROLA", Req::Exit),
        ],
        allies: vec![AllySpawn {
            room: 1,
            col: 5,
            row: 2,
            kind: AllyKind::Templar,
            greet: "GUALDIM PAIS: FOR GOD AND PORTUGAL!",
            thanks: "GUALDIM PAIS: THE GATE HOLDS. GO!",
        }],
        boss_scale: 1.0,
        storm: false,
    }
}

/// Mission: the battle of Aljubarrota, 14 August 1385.
///   y0: Ermida de São Jorge | Rua da Aldeia    | O Forno da Padeira | Aldeia de Aljubarrota
///   y1: Quadrado Português  | As Covas de Lobo | Ala dos Namorados  | Estandarte de Castela
pub fn aljubarrota() -> Level {
    let rooms = vec![
        room("QUADRADO PORTUGUÊS", Battlefield, 0, 1, ["                ", "                ", "#__^_______b____"]),
        room("AS COVAS DE LOBO", Battlefield, 1, 1, ["                ", "                ", "___ ____ ___ ___"]),
        room("ALA DOS NAMORADOS", Battlefield, 2, 1, ["                ", "      ______    ", "______^^________"]),
        room("ESTANDARTE DE CASTELA", Battlefield, 3, 1, ["           ____ ", "        ___     ", "_______P_______#"]),
        room("ALDEIA DE ALJUBARROTA", Village, 3, 0, ["                ", "                ", "____________ __#"]),
        room("O FORNO DA PADEIRA", Bakery, 2, 0, ["################", "                ", "_b____o_____b___"]),
        room("RUA DA ALDEIA", Village, 1, 0, ["                ", "        ____    ", "____^____ ______"]),
        room("ERMIDA DE SÃO JORGE", Village, 0, 0, ["                ", "                ", "#__D_____P______"]),
    ];
    Level {
        title: "ALJUBARROTA 1385",
        subtitle: "A BATALHA REAL",
        briefing: "ALJUBARROTA, 14 AUGUST 1385.\n\n\
THE GREAT CASTILIAN ARMY MARCHES TO CROWN ITS KING IN LISBOA. THE SMALL PORTUGUESE ARMY \
WAITS ON THE HILL, BEHIND STAKES AND HIDDEN PITS - THE WOLF PITS.\n\n\
CROSS THE BATTLEFIELD, CAPTURE THE STANDARD OF CASTILE, DEFEAT THEIR CHAMPION. \
AND IN THE VILLAGE, THE BAKER WOMAN BRITES DE ALMEIDA HAS FOUND ENEMIES HIDING IN HER OVEN...",
        intro: "HOLD THE SQUARE! BEWARE THE WOLF PITS!",
        victory: ["14 AUGUST 1385 - VICTORY!", "PORTUGAL STAYS FREE. THE PADEIRA BECOMES A LEGEND."],
        boss_name: "THE CASTILIAN CHAMPION",
        faction: Faction::Castile,
        rooms,
        items: vec![
            item(0, 8, 2, Potion),
            item(2, 10, 1, Potion),
            item(3, 12, 2, Standard),
            item(6, 10, 1, LifePotion),
            item(4, 3, 2, Potion),
        ],
        spawns: vec![
            spawn(1, 6, 2, Guard),
            spawn(2, 10, 2, Guard),
            spawn(2, 9, 1, Captain),
            spawn(3, 9, 2, Boss),
            spawn(4, 6, 2, Guard),
            spawn(5, 4, 2, Guard),
            spawn(5, 7, 2, Guard),
            spawn(5, 13, 2, Guard),
            spawn(6, 12, 2, Guard),
            spawn(7, 10, 2, Captain),
        ],
        links: vec![],
        start: (0, 1, 2),
        start_sword: true,
        tasks: vec![
            task("CAPTURE THE STANDARD OF CASTILE", Req::Item(Standard)),
            task("DEFEAT THE CASTILIAN CHAMPION", Req::Boss),
            task("HELP THE PADEIRA DE ALJUBARROTA", Req::ClearRoom(5)),
            task("REACH THE CHAPEL OF SÃO JORGE", Req::Exit),
        ],
        allies: vec![AllySpawn {
            room: 5,
            col: 10,
            row: 2,
            kind: AllyKind::Padeira,
            greet: "PADEIRA: THEY HID IN MY OVEN! HELP ME!",
            thanks: "PADEIRA: OBRIGADA, SENHOR! NOT ONE ESCAPED!",
        }],
        boss_scale: 1.0,
        storm: false,
    }
}

/// Mission: rounding the Cape of Storms, 1488, through a tempest.
///   y0 (deck): Castelo de Proa | Convés na Tempestade | Mastro Grande | Tombadilho
///   y1 (hold): Proa            | Camarata             | Paiol         | Porão Alagado
pub fn cabo() -> Level {
    let rooms = vec![
        room("TOMBADILHO NA TEMPESTADE", StormDeck, 3, 0, ["                ", "         ____  #", "#___ ____b_____#"]),
        room("PORÃO ALAGADO", ShipHold, 3, 1, ["#_____~~____ __#", "_____t_____ ___#", "______b______b_#"]),
        room("PAIOL DA PÓLVORA", ShipHold, 2, 1, ["################", "_____^^____ ____", "___b_______b____"]),
        room("CAMARATA", ShipHold, 1, 1, ["################", "___t____ _______", "__b_______b_____"]),
        room("PORÃO DA PROA", ShipHold, 0, 1, ["#______ _______#", "#___ ____t______", "#_______________"]),
        room("CASTELO DE PROA", StormDeck, 0, 0, ["                ", "#_D____         ", "#_________ _____"]),
        room("CONVÉS NA TEMPESTADE", StormDeck, 1, 0, ["      ___       ", "   ___     ___  ", "______P_________"]),
        room("MASTRO GRANDE", StormDeck, 2, 0, ["                ", "                ", "____b____P_____#"]),
    ];
    Level {
        title: "CABO DAS TORMENTAS 1488",
        subtitle: "O GIGANTE ADAMASTOR",
        briefing: "THE SOUTHERN TIP OF AFRICA, 1488.\n\n\
FOR THIRTEEN DAYS THE STORM HAS PUSHED THE CARAVEL SOUTH. THE COMPASS IS LOST, \
THE HOLD IS FLOODING AND PHANTOM SAILORS WALK THE DECKS.\n\n\
FIND THE COMPASS AND THE STONE PADRÃO OF THE KING, THEN FACE THE GIANT ADAMASTOR, \
SPIRIT OF THE CAPE, AND STEER THE SHIP INTO THE INDIAN OCEAN.",
        intro: "THE STORM RAGES! GO BELOW DECK!",
        victory: ["THE CAPE OF STORMS IS ROUNDED", "THE KING NAMES IT: CAPE OF GOOD HOPE!"],
        boss_name: "THE GIANT ADAMASTOR",
        faction: Faction::Phantoms,
        rooms,
        items: vec![
            item(0, 11, 1, Potion),
            item(1, 3, 2, Compass),
            item(2, 13, 1, Potion),
            item(3, 13, 1, Potion),
            item(4, 2, 0, Padrao),
            item(6, 7, 0, LifePotion),
        ],
        spawns: vec![
            spawn(1, 9, 2, Guard),
            spawn(2, 8, 2, Guard),
            spawn(2, 2, 1, Guard),
            spawn(3, 6, 2, Captain),
            spawn(4, 12, 1, Guard),
            spawn(5, 12, 2, Captain),
            spawn(6, 11, 2, Guard),
            spawn(7, 6, 2, Boss),
        ],
        links: vec![],
        start: (0, 13, 2),
        start_sword: true,
        tasks: vec![
            task("RECOVER THE SHIP'S COMPASS", Req::Item(Compass)),
            task("FIND THE STONE PADRÃO", Req::Item(Padrao)),
            task("FACE THE GIANT ADAMASTOR", Req::Boss),
            task("ROUND THE CAPE: TO THE BOW CABIN", Req::Exit),
        ],
        allies: vec![],
        boss_scale: 1.5,
        storm: true,
    }
}

/// Final mission: the conquest of Lisboa and of the Castelo dos Mouros in Sintra, 1147.
///   y0: Castelo dos Mouros | Torre Real      | Cisterna Moura     | Muralha dos Mouros | Penedos da Serra
///   y1: Margem do Tejo     | Torre de Cerco  | Muralha de Lisboa  | Estrada de Sintra  | Serra de Sintra
pub fn lisboa_sintra() -> Level {
    let rooms = vec![
        room("MARGEM DO TEJO", CityWall, 0, 1, ["                ", "                ", "#__b_____b______"]),
        room("TORRE DE CERCO", Battlefield, 1, 1, ["        ____    ", "    ____        ", "________________"]),
        room("MURALHA DE LISBOA", CityWall, 2, 1, ["####_____  #####", "___ ___________#", "_____t_______L__"]),
        room("ESTRADA DE SINTRA", Sintra, 3, 1, ["                ", "                ", "____ _____^^____"]),
        room("SERRA DE SINTRA", Sintra, 4, 1, ["      ____ ____#", "   _____ ______#", "_______________#"]),
        room("PENEDOS DA SERRA", Sintra, 4, 0, ["                ", "  _____         ", "____________ __#"]),
        room("MURALHA DOS MOUROS", Sintra, 3, 0, ["                ", "       _____    ", "___^^___________"]),
        room("CISTERNA MOURA", Dungeon, 2, 0, ["################", "_____ ____~_____", "______t_______b_"]),
        room("TORRE REAL", Keep, 1, 0, ["################", "                ", "_P_____t____P___"]),
        room("CASTELO DOS MOUROS", Sintra, 0, 0, ["                ", "#___ ______     ", "#__D____________"]),
    ];
    Level {
        title: "LISBOA E SINTRA 1147",
        subtitle: "O CASTELO DOS MOUROS",
        briefing: "THE TAGUS, OCTOBER 1147.\n\n\
THE CRUSADER FLEET AND YOUR ARMY HAVE BESIEGED LISBOA FOR MONTHS. TODAY THE GREAT SIEGE \
TOWER ROLLS AGAINST THE WALLS. TAKE THE CITY, THEN MARCH INTO THE MISTY HILLS OF SINTRA.\n\n\
ABOVE THE FOREST STANDS THE CASTELO DOS MOUROS. DEFEAT ITS WALI AND RAISE YOUR BANNER: \
THE LAST STEP TO A KINGDOM FROM THE MINHO TO THE TAGUS.",
        intro: "THE SIEGE TOWER MOVES! TO THE WALLS!",
        victory: ["OCTOBER 1147: LISBOA AND SINTRA ARE TAKEN", "THE KINGDOM OF PORTUGAL REACHES THE TAGUS."],
        boss_name: "THE WALI OF SINTRA",
        faction: Faction::Lisbon,
        rooms,
        items: vec![
            item(1, 10, 0, LifePotion),
            item(2, 5, 0, Key),
            item(3, 1, 2, Potion),
            item(5, 4, 1, Potion),
            item(7, 13, 1, Potion),
            item(9, 2, 1, Banner),
        ],
        spawns: vec![
            spawn(0, 12, 2, Guard),
            spawn(1, 9, 2, Guard),
            spawn(1, 12, 2, Guard),
            spawn(2, 12, 1, Guard),
            spawn(2, 9, 2, Guard),
            spawn(3, 13, 2, Guard),
            spawn(4, 12, 1, Captain),
            spawn(5, 6, 2, Guard),
            spawn(6, 10, 1, Guard),
            spawn(6, 12, 2, Guard),
            spawn(7, 9, 2, Guard),
            spawn(7, 2, 1, Captain),
            spawn(8, 5, 2, Boss),
            spawn(9, 8, 1, Captain),
        ],
        links: vec![],
        start: (0, 1, 2),
        start_sword: true,
        tasks: vec![
            task("HELP THE CRUSADERS AT THE SIEGE TOWER", Req::ClearRoom(1)),
            task("TAKE THE KEY OF THE GATE OF LISBOA", Req::Item(Key)),
            task("DEFEAT THE WALI OF SINTRA", Req::Boss),
            task("RAISE THE BANNER OVER THE CASTLE", Req::Item(Banner)),
            task("ENTER THE CASTELO DOS MOUROS", Req::Exit),
        ],
        allies: vec![AllySpawn {
            room: 1,
            col: 3,
            row: 2,
            kind: AllyKind::Crusader,
            greet: "CRUSADER: TO THE WALLS OF LISBOA!",
            thanks: "CRUSADER: THE TOWER IS OURS! ONWARD, KING!",
        }],
        boss_scale: 1.15,
        storm: false,
    }
}
