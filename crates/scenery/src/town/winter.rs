//! The edge of the town in snow.

/// What grows and what is trodden.
pub const GROUND: &str = r#"{"seed":17,"season":"winter","paths":[{"pts":[[-40,3],[-3,2.6],[40,3.4]],"wide":2.2,"kind":"earth"},{"pts":[[-5.4,-1.8],[-4.6,2]],"wide":1.1,"kind":"earth"},{"pts":[[7.4,-2],[6.6,2.4]],"wide":1.1,"kind":"earth"}],"yards":[]}"#;
/// The hour and the weather.
pub const LIGHT: &str = r#"{"hour":19.7,"weather":"clear","haze":1}"#;
/// Who is there: `person` is the number of the one drawn.
pub const PEOPLE: &[&str] = &[
    r#"{"person":25,"action":"walk","at":[0,3],"path":[[-8,2.6],[7,3],[7,3.7],[-8,3.4]]}"#,
    r#"{"person":12,"action":"chop","at":[1.6,0.9],"turn":180}"#,
    r#"{"person":36,"action":"idle","at":[7.6,1.2],"turn":90}"#,
    r#"{"person":7,"action":"idle","at":[-3.8,-0.4],"turn":20}"#,
];
/// What stands there.
pub const THINGS: &[&str] = &[
    r#"{"kind":"house","at":[-5.4,-4.6],"seed":41,"season":"winter","wide":8,"deep":5.5,"storeys":1,"walls":"stone","roof":"slate","wealth":55,"age":40}"#,
    r#"{"kind":"house","at":[7.6,-5],"seed":47,"season":"winter","wide":6.5,"deep":5,"storeys":1,"walls":"log","roof":"thatch","wealth":28,"age":55}"#,
    // the wood behind
    r#"{"kind":"pine","at":[1.4,-7.4],"seed":2,"season":"winter","tall":8}"#,
    r#"{"kind":"pine","at":[3,-10.6],"seed":5,"season":"winter","tall":7}"#,
    r#"{"kind":"pine","at":[13.4,-7.6],"seed":7,"season":"winter","tall":8.5}"#,
    r#"{"kind":"pine","at":[-1.4,-11],"seed":9,"season":"winter","tall":8}"#,
    r#"{"kind":"pine","at":[11,-10.4],"seed":11,"season":"winter","tall":7}"#,
    r#"{"kind":"oak","at":[-12.6,-3],"seed":9,"season":"winter","tall":7}"#,
    r#"{"kind":"hedge","at":[-10.6,-8.6],"seed":3,"long":5,"season":"winter"}"#,
    // by the doors
    r#"{"kind":"woodpile","season":"winter","at":[0.6,-2.3],"seed":3}"#,
    r#"{"kind":"crates","season":"winter","at":[-9,-0.9],"seed":3,"turn":18}"#,
    r#"{"kind":"barrel","season":"winter","at":[-7.9,-1.1],"seed":6}"#,
    r#"{"kind":"bench","season":"winter","at":[-2.6,-1.2],"seed":4}"#,
    r#"{"kind":"sack","season":"winter","at":[4.7,-1.8],"seed":3}"#,
    r#"{"kind":"barrel","season":"winter","at":[10.4,-1.8],"seed":2}"#,
    r#"{"kind":"chopping","season":"winter","at":[1.6,-0.2],"seed":5}"#,
    // the carter just in
    r#"{"kind":"cart","season":"winter","at":[10.2,1],"seed":6,"turn":-82,"load":"barrels"}"#,
    r#"{"kind":"lantern","season":"winter","at":[-1.2,0.9],"seed":4}"#,
    r#"{"kind":"fence","season":"winter","at":[-9.6,5.2],"seed":8,"long":7}"#,
    r#"{"kind":"fence","season":"winter","at":[7.4,5.3],"seed":5,"long":8}"#,
    r#"{"kind":"signpost","season":"winter","at":[1.8,5.4],"seed":2}"#,
    r#"{"kind":"wheelbarrow","season":"winter","at":[-3.4,6.4],"seed":3,"load":"logs","turn":65}"#,
    r#"{"kind":"log","season":"winter","at":[-7,7.8],"seed":4,"turn":8}"#,
    r#"{"kind":"bush","season":"winter","at":[4.6,7.6],"seed":2}"#,
    r#"{"kind":"rock","at":[-13,6.8],"seed":5,"season":"winter"}"#,
    r#"{"kind":"stump","at":[9,7.6],"seed":2,"season":"winter"}"#,
];
