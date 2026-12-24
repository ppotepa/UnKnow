//! A street with a well, on a clear afternoon.

/// What grows and what is trodden.
pub const GROUND: &str = r#"{"seed":4,"season":"summer","paths":[{"pts":[[-40,2.6],[-14,2.2],[-4,2.7],[6,2.1],[16,2.6],[40,1.6]],"wide":2.7,"kind":"earth"},{"pts":[[-5.6,-2.6],[-5.2,1.6]],"wide":1.3,"kind":"earth"},{"pts":[[8.7,-2.4],[8.4,1.5]],"wide":1.2,"kind":"earth"},{"pts":[[10.2,3.4],[10.1,7.2]],"wide":0.9,"kind":"earth"}],"yards":[{"at":[1.7,-0.3],"r":2.5,"kind":"cobble"}]}"#;
/// The hour and the weather.
pub const LIGHT: &str = r#"{"hour":15,"weather":"clear","haze":1}"#;
/// Who is there: `person` is the number of the one drawn.
pub const PEOPLE: &[&str] = &[
    r#"{"person":4,"action":"walk","at":[-4,2.4],"path":[[-9,2.1],[-1,2.9],[5,2.3],[5,3.2],[-1,3.7],[-9,3]]}"#,
    r#"{"person":8,"action":"chop","at":[-0.4,-3],"turn":35}"#,
    r#"{"person":11,"action":"idle","at":[-7.6,1.1],"turn":200}"#,
    r#"{"person":21,"action":"idle","at":[3.6,0.7],"turn":-60}"#,
];
/// What stands there.
pub const THINGS: &[&str] = &[
    // the row of the street
    r#"{"kind":"house","at":[-6.2,-6],"seed":3,"wide":7.5,"deep":6,"storeys":2,"gable":"front","walls":"timber","roof":"tiles","wealth":62,"age":30}"#,
    r#"{"kind":"house","at":[8.4,-5.4],"seed":8,"wide":8,"deep":5.5,"storeys":1,"gable":"side","walls":"plaster","roof":"thatch","wealth":35,"age":55}"#,
    r#"{"kind":"house","at":[-15.6,-6.6],"seed":12,"wide":8,"deep":6,"storeys":1,"walls":"stone","roof":"shingles","wealth":45,"age":50,"trade":"smith"}"#,
    // behind: another roof, a hedge and trees
    r#"{"kind":"house","at":[5.2,-13.6],"seed":16,"wide":7,"deep":5,"storeys":1,"walls":"log","roof":"shingles","wealth":30,"age":45}"#,
    r#"{"kind":"hedge","at":[0.4,-9.5],"seed":2,"long":5,"tall":1.5}"#,
    r#"{"kind":"oak","at":[1.6,-7],"seed":5,"tall":7.5}"#,
    r#"{"kind":"pine","at":[-1.2,-12.2],"seed":3,"tall":7}"#,
    r#"{"kind":"birch","at":[14,-3.4],"seed":4}"#,
    // the well
    r#"{"kind":"well","at":[1.7,-0.5],"seed":2}"#,
    r#"{"kind":"lantern","at":[-1.9,0.5],"seed":1}"#,
    r#"{"kind":"bench","at":[4.3,-1.7],"seed":3,"turn":-20}"#,
    // the baker's stall and its stock
    r#"{"kind":"stall","at":[-8.7,-0.2],"seed":4,"trade":"bread","turn":6}"#,
    r#"{"kind":"crates","at":[-10.9,-2],"seed":5,"turn":14}"#,
    r#"{"kind":"sack","at":[-10.9,-0.5],"seed":2}"#,
    r#"{"kind":"barrel","at":[-3,-2.2],"seed":1}"#,
    r#"{"kind":"barrel","at":[-2,-2.3],"seed":2}"#,
    r#"{"kind":"flowers","at":[6.4,-1.83],"seed":2,"long":1.4,"deep":0.6}"#,
    r#"{"kind":"woodpile","at":[11.4,-1.9],"seed":2}"#,
    r#"{"kind":"cart","at":[6.3,0.2],"seed":4,"turn":96}"#,
    // the near side: fences, the kitchen garden behind its arch
    r#"{"kind":"fence","at":[5.6,5.5],"seed":3,"long":7,"turn":0}"#,
    r#"{"kind":"arch","at":[10.2,5.5],"seed":3,"bloom":"pink"}"#,
    r#"{"kind":"fence","at":[13.1,5.5],"seed":5,"long":4}"#,
    r#"{"kind":"garden","at":[4.3,7.3],"seed":2,"crop":"cabbages","edge":"boards"}"#,
    r#"{"kind":"garden","at":[7.3,7.3],"seed":4,"crop":"mixed","edge":"boards"}"#,
    r#"{"kind":"wheelbarrow","at":[10.9,7.6],"seed":2,"load":"earth","turn":-55}"#,
    r#"{"kind":"fence","at":[-8.6,5.8],"seed":6,"long":6,"turn":-2}"#,
    r#"{"kind":"apple","at":[-3.2,7],"seed":3,"tall":3.4,"leaves":60}"#,
    r#"{"kind":"bush","at":[-12.6,6.4],"seed":3}"#,
    r#"{"kind":"rock","at":[-0.6,7.6],"seed":4,"size":0.55}"#,
];
