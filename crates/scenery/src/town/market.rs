//! The same trade after dusk: lanterns, lit windows.

/// What grows and what is trodden.
pub const GROUND: &str = r#"{"seed":9,"season":"summer","paths":[{"pts":[[-40,1],[40,1]],"wide":3,"kind":"cobble"}],"yards":[{"at":[0,1.3],"d":[25,11],"kind":"cobble"}]}"#;
/// The hour and the weather.
pub const LIGHT: &str = r#"{"hour":20.6,"weather":"clear","haze":1}"#;
/// Who is there: `person` is the number of the one drawn.
pub const PEOPLE: &[&str] = &[
    r#"{"person":11,"action":"idle","at":[-5.2,1],"turn":180}"#,
    r#"{"person":4,"action":"walk","at":[0,2.3],"path":[[-6,2.6],[4,2.2],[4,3.5],[-6,3.7]]}"#,
    r#"{"person":15,"action":"idle","at":[4.8,0.9],"turn":170}"#,
    r#"{"person":27,"action":"idle","at":[0.6,0.4],"turn":-70}"#,
    r#"{"person":30,"action":"idle","at":[-0.6,0.7],"turn":95}"#,
];
/// What stands there.
pub const THINGS: &[&str] = &[
    r#"{"kind":"house","at":[-7,-7],"seed":21,"wide":8,"deep":6,"storeys":2,"walls":"timber","roof":"slate","trade":"tavern","wealth":70,"age":25}"#,
    r#"{"kind":"house","at":[1.6,-7],"seed":22,"wide":6,"deep":6.5,"storeys":2,"gable":"front","walls":"brick","roof":"tiles","trade":"store","wealth":80,"age":15}"#,
    r#"{"kind":"house","at":[9.8,-7],"seed":23,"wide":7.5,"deep":6,"storeys":1,"walls":"plaster","roof":"tiles","trade":"baker","wealth":50,"age":40}"#,
    // behind and between the houses
    r#"{"kind":"pine","at":[-1.9,-12.4],"seed":4,"tall":8}"#,
    r#"{"kind":"birch","at":[5.9,-10.6],"seed":6,"tall":8,"leaves":55}"#,
    r#"{"kind":"oak","at":[-13.6,-7.4],"seed":8,"tall":7,"leaves":55}"#,
    // the shops' awnings and the tavern's tables
    r#"{"kind":"awning","at":[0.1,-2.9],"seed":3,"wide":2.4,"out":1.2,"colour":"blue"}"#,
    r#"{"kind":"awning","at":[10.15,-3.07],"seed":6,"wide":2.6,"out":1.2,"colour":"ochre"}"#,
    r#"{"kind":"boardtable","at":[-10,-1.9],"seed":2,"laid":"mugs"}"#,
    r#"{"kind":"boardtable","at":[-3.7,-2.45],"seed":5,"laid":"a meal","long":1.6}"#,
    r#"{"kind":"barrel","at":[-11.7,-3.1],"seed":4}"#,
    r#"{"kind":"barrel","at":[-12.6,-2.6],"seed":5}"#,
    // the row of stalls
    r#"{"kind":"stall","at":[-5.4,0.1],"seed":2,"trade":"vegetables","turn":5}"#,
    r#"{"kind":"stall","at":[4.6,-0.6],"seed":5,"trade":"cloth","turn":-4}"#,
    r#"{"kind":"stall","at":[8.9,0.3],"seed":7,"trade":"pots","turn":-12}"#,
    r#"{"kind":"notice","at":[-1.9,-2.9],"seed":2}"#,
    r#"{"kind":"crate","at":[2.3,-1.2],"seed":2,"turn":20}"#,
    r#"{"kind":"basket","at":[-3.3,0.2],"seed":3}"#,
    r#"{"kind":"crates","at":[11.3,1.6],"seed":2,"turn":-30}"#,
    r#"{"kind":"lantern","at":[-8.2,0.9],"seed":1}"#,
    r#"{"kind":"lantern","at":[-0.6,-1.2],"seed":2}"#,
    r#"{"kind":"lantern","at":[6.6,3.6],"seed":3}"#,
    // the lower side: stalls that face the square, the carter, trees at the corners
    r#"{"kind":"stall","at":[-3.2,6],"seed":9,"trade":"fish","turn":184}"#,
    r#"{"kind":"stall","at":[2.4,6.3],"seed":11,"trade":"bread","turn":175}"#,
    r#"{"kind":"crates","at":[5,6.6],"seed":7,"turn":200}"#,
    r#"{"kind":"sack","at":[-0.5,6.4],"seed":4}"#,
    r#"{"kind":"cart","at":[-9.6,4.9],"seed":3,"turn":70}"#,
    r#"{"kind":"hedge","at":[9.7,7.6],"seed":5,"long":5,"tall":1}"#,
    r#"{"kind":"oak","at":[14,6.8],"seed":3,"tall":5,"leaves":50}"#,
    r#"{"kind":"bush","at":[-12.8,7.6],"seed":6}"#,
    r#"{"kind":"flowers","at":[-6.6,8],"seed":3}"#,
];
