//! A poor yard at harvest.

/// What grows and what is trodden.
pub const GROUND: &str = r#"{"seed":14,"season":"autumn","paths":[{"pts":[[-40,5.6],[-6,5.2],[4,5.7],[40,4.8]],"wide":2.2,"kind":"earth"},{"pts":[[-3.9,-1.6],[-2.6,2],[-1.6,5]],"wide":1.2,"kind":"earth"}],"yards":[{"at":[-1,-0.2],"d":[9,3.4],"kind":"earth"}]}"#;
/// The hour and the weather.
pub const LIGHT: &str = r#"{"hour":16.6,"weather":"cloudy","haze":1}"#;
/// Who is there: `person` is the number of the one drawn.
pub const PEOPLE: &[&str] = &[
    r#"{"person":33,"action":"dig","at":[-1,1.2],"turn":30}"#,
    r#"{"person":18,"action":"haul","at":[3,6],"path":[[-8,5.2],[8,5],[8,5.9],[-8,6.1]]}"#,
    r#"{"person":9,"action":"chop","at":[-6.3,0.2],"turn":-60}"#,
];
/// What stands there.
pub const THINGS: &[&str] = &[
    r#"{"kind":"house","at":[-4.4,-4.6],"seed":31,"season":"autumn","wide":8.5,"deep":5.5,"storeys":1,"walls":"log","roof":"thatch","wealth":14,"age":75}"#,
    r#"{"kind":"shed","season":"autumn","at":[4.6,-4.6],"seed":3}"#,
    r#"{"kind":"hay","season":"autumn","at":[8.4,-3.4],"seed":2}"#,
    // the orchard and the wind break behind
    r#"{"kind":"hedge","at":[1.6,-8.6],"seed":4,"long":7,"tall":1.4,"season":"autumn"}"#,
    r#"{"kind":"apple","at":[-0.4,-11],"seed":6,"season":"autumn","tall":4}"#,
    r#"{"kind":"apple","at":[4.6,-10.6],"seed":8,"season":"autumn","tall":3.6,"leaves":60}"#,
    r#"{"kind":"oak","at":[-11.6,-4.4],"seed":7,"season":"autumn","tall":7}"#,
    r#"{"kind":"birch","at":[9.8,-8],"seed":3,"season":"autumn"}"#,
    r#"{"kind":"apple","at":[12.4,0.6],"seed":4,"season":"autumn","tall":3.6}"#,
    // wood
    r#"{"kind":"chopping","at":[-7.2,1.2],"seed":3}"#,
    r#"{"kind":"woodpile","season":"autumn","at":[-9.4,-1],"seed":4}"#,
    // the meal outside
    r#"{"kind":"boardtable","season":"autumn","at":[-10.2,1.7],"seed":4,"laid":"a meal"}"#,
    // harvest coming in
    r#"{"kind":"cart","season":"autumn","at":[2.4,1.4],"seed":2,"turn":64}"#,
    r#"{"kind":"crates","season":"autumn","at":[2.1,-2],"seed":6,"turn":-12}"#,
    r#"{"kind":"basket","season":"autumn","at":[4.4,1.6],"seed":4}"#,
    r#"{"kind":"sack","season":"autumn","at":[3.9,-2.1],"seed":5}"#,
    r#"{"kind":"washing","season":"autumn","at":[7.4,0.9],"seed":3}"#,
    r#"{"kind":"beehive","season":"autumn","at":[11.6,-2.6],"seed":2}"#,
    r#"{"kind":"trough","season":"autumn","at":[0.4,-1.1],"seed":2}"#,
    r#"{"kind":"ladder","season":"autumn","at":[6.5,-2.2],"seed":2}"#,
    r#"{"kind":"fence","season":"autumn","at":[-6.5,3.7],"seed":4,"long":7}"#,
    r#"{"kind":"fence","season":"autumn","at":[5.8,3.9],"seed":9,"long":9}"#,
    // the garden over the way
    r#"{"kind":"garden","season":"autumn","at":[1.6,8],"seed":3,"crop":"cabbages","edge":"logs"}"#,
    r#"{"kind":"garden","season":"autumn","at":[4.6,8.1],"seed":7,"crop":"leeks","edge":"logs"}"#,
    r#"{"kind":"wheelbarrow","season":"autumn","at":[7.2,7.8],"seed":5,"load":"cabbages","turn":-70}"#,
    r#"{"kind":"arch","season":"autumn","at":[-1.4,7.5],"seed":2}"#,
    r#"{"kind":"bush","season":"autumn","at":[-5,8],"seed":4}"#,
    r#"{"kind":"stump","at":[-9,8],"seed":3,"season":"autumn"}"#,
];
