//! Reading a package: `manifest.ron`, then every file it names, each as a value of the schema.

use crate::diag::{file_of, locate, Diag};
use crate::schema::{
    Acts, Catalogue, Families, FunctionWords, General, GrammarFile, Lexicon, Lists, Manifest, Morphology, Overlay, Sections, Ui, Valency, Wording,
};
use ron::extensions::Extensions;
use serde::de::DeserializeOwned;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// The manifest, in the package folder.
pub(crate) const MANIFEST: &str = "manifest.ron";

/// A package as read: every file parsed, nothing checked beyond the syntax and the types of the schema.
#[derive(Debug, Clone)]
pub struct Package {
    /// The package folder, as given to `load`.
    pub root: PathBuf,
    pub manifest: Manifest,
    /// (path relative to `root`, content), in manifest order.
    pub lexicon: Vec<(String, Lexicon)>,
    pub overlay: (String, Overlay),
    pub valency: Vec<(String, Valency)>,
    pub function: (String, FunctionWords),
    /// The files of shared parts, whole; each grammar holds the ones it uses after its own files.
    pub parts: Vec<(String, GrammarFile)>,
    pub grammars: Vec<Grammar>,
    pub families: (String, Families),
    /// (emit name, path, content).
    pub sections: Vec<(String, String, Sections)>,
    /// The rules of regular forms, when the manifest names them.
    pub morphology: Option<(String, Morphology)>,
    /// The parts the manifest may name, each as (path, content) in manifest order.
    pub general: Vec<(String, General)>,
    pub lists: Vec<(String, Lists)>,
    pub catalogue: Vec<(String, Catalogue)>,
    /// The wording a speaker varies, when the manifest names it.
    pub variation: Option<(String, Wording)>,
    /// The lines the game writes itself, when the manifest names them.
    pub ui: Option<(String, Ui)>,
    /// The rows of the acts and the set words, when the manifest names them.
    pub acts: Option<(String, Acts)>,
    /// The text of every file read, by path relative to `root` (the manifest included), for the lines of a report.
    pub(crate) texts: BTreeMap<String, String>,
}

/// One grammar text of the engine: the files it is made of, in order.
#[derive(Debug, Clone)]
pub struct Grammar {
    pub emit: String,
    pub recipes: Option<String>,
    pub files: Vec<(String, GrammarFile)>,
}

/// One RON text as a value of the schema. The extensions `implicit_some` and `unwrap_variant_newtypes` are on for
/// every file, whether or not it names them. A parse error carries the line ron gives.
pub fn parse<T: DeserializeOwned>(file: &str, text: &str) -> Result<T, Diag> {
    let options =
        ron::Options::default().with_default_extension(Extensions::IMPLICIT_SOME | Extensions::UNWRAP_VARIANT_NEWTYPES);
    options.from_str::<T>(text).map_err(|error| {
        Diag::new(file, error.span.start.line as u32, format!("{} (column {})", error.code, error.span.start.col))
    })
}

/// Reads the files of a package and keeps their texts; a file that cannot be read or parsed adds a `Diag`.
struct Reader<'a> {
    dir: &'a Path,
    manifest_text: &'a str,
    texts: BTreeMap<String, String>,
    diags: Vec<Diag>,
}

impl Reader<'_> {
    fn read<T: DeserializeOwned>(&mut self, rel: &str) -> Option<T> {
        let text = match fs::read_to_string(self.dir.join(rel)) {
            Ok(text) => text,
            Err(error) => {
                // The place of a missing file is the line of the manifest that names it.
                let line = locate(self.manifest_text, rel);
                self.diags.push(Diag::new(file_of(self.dir, MANIFEST), line, format!("cannot read {rel}: {error}")));
                return None;
            }
        };
        let parsed = parse::<T>(&file_of(self.dir, rel), &text);
        self.texts.insert(rel.to_string(), text);
        match parsed {
            Ok(value) => Some(value),
            Err(diag) => {
                self.diags.push(diag);
                None
            }
        }
    }

    /// Every file of a list, as (path, content); a file that fails is left out and reported.
    fn read_all<T: DeserializeOwned>(&mut self, paths: &[String]) -> Vec<(String, T)> {
        paths.iter().filter_map(|rel| self.read::<T>(rel).map(|value| (rel.clone(), value))).collect()
    }
}

/// `parse` on `manifest.ron` and on every file it names. Every problem found is returned, not the first.
pub fn load(dir: &Path) -> Result<Package, Vec<Diag>> {
    let manifest_file = file_of(dir, MANIFEST);
    let manifest_text = match fs::read_to_string(dir.join(MANIFEST)) {
        Ok(text) => text,
        Err(error) => return Err(vec![Diag::new(manifest_file, 0, format!("cannot read the manifest: {error}"))]),
    };
    let manifest: Manifest = parse(&manifest_file, &manifest_text).map_err(|diag| vec![diag])?;

    let mut reader = Reader { dir, manifest_text: &manifest_text, texts: BTreeMap::new(), diags: Vec::new() };
    reader.texts.insert(MANIFEST.to_string(), manifest_text.clone());
    let lexicon = reader.read_all::<Lexicon>(&manifest.lexicon);
    let overlay = reader.read::<Overlay>(&manifest.overlay);
    let valency = reader.read_all::<Valency>(&manifest.valency);
    let function = reader.read::<FunctionWords>(&manifest.function);
    let parts = reader.read_all::<GrammarFile>(&manifest.parts);
    let mut grammars = Vec::new();
    for entry in &manifest.grammars {
        let mut files = reader.read_all::<GrammarFile>(&entry.files);
        files.extend(crate::parts::used(&parts, &files));
        grammars.push(Grammar { emit: entry.emit.clone(), recipes: entry.recipes.clone(), files });
    }
    let families = reader.read::<Families>(&manifest.families);
    let mut sections = Vec::new();
    for entry in &manifest.sections {
        if let Some(content) = reader.read::<Sections>(&entry.file) {
            sections.push((entry.emit.clone(), entry.file.clone(), content));
        }
    }
    let morphology = manifest.morphology.as_ref().and_then(|rel| reader.read::<Morphology>(rel).map(|value| (rel.clone(), value)));
    let general = reader.read_all::<General>(&manifest.general);
    let lists = reader.read_all::<Lists>(&manifest.lists);
    let catalogue = reader.read_all::<Catalogue>(&manifest.catalogue);
    let variation = manifest.variation.as_ref().and_then(|rel| reader.read::<Wording>(rel).map(|value| (rel.clone(), value)));
    let ui = manifest.ui.as_ref().and_then(|rel| reader.read::<Ui>(rel).map(|value| (rel.clone(), value)));
    let acts = manifest.acts.as_ref().and_then(|rel| reader.read::<Acts>(rel).map(|value| (rel.clone(), value)));
    let Reader { texts, diags, .. } = reader;
    let (Some(overlay), Some(function), Some(families)) = (overlay, function, families) else {
        return Err(diags);
    };
    if !diags.is_empty() {
        return Err(diags);
    }
    Ok(Package {
        root: dir.to_path_buf(),
        overlay: (manifest.overlay.clone(), overlay),
        function: (manifest.function.clone(), function),
        families: (manifest.families.clone(), families),
        manifest,
        lexicon,
        valency,
        parts,
        grammars,
        sections,
        morphology,
        general,
        lists,
        catalogue,
        variation,
        ui,
        acts,
        texts,
    })
}

/// The paths a manifest names, relative to the package folder, in manifest order and with repeats: the legend, the
/// parts of the lexicon, the overlay, the parts of the valency, the function words, the shared parts, the files of each grammar, the
/// families, the tables of sections, then the parts a manifest may name: the rules of forms, the general words, the
/// word lists, the catalogue and the wording.
pub(crate) fn named_files(manifest: &Manifest) -> Vec<&str> {
    let mut named: Vec<&str> = vec![manifest.legend.as_str()];
    named.extend(manifest.lexicon.iter().map(String::as_str));
    named.push(manifest.overlay.as_str());
    named.extend(manifest.valency.iter().map(String::as_str));
    named.push(manifest.function.as_str());
    named.extend(manifest.parts.iter().map(String::as_str));
    for entry in &manifest.grammars {
        named.extend(entry.files.iter().map(String::as_str));
    }
    named.push(manifest.families.as_str());
    named.extend(manifest.sections.iter().map(|entry| entry.file.as_str()));
    named.extend(manifest.morphology.as_deref());
    named.extend(manifest.general.iter().map(String::as_str));
    named.extend(manifest.lists.iter().map(String::as_str));
    named.extend(manifest.catalogue.iter().map(String::as_str));
    named.extend(manifest.variation.as_deref());
    named.extend(manifest.ui.as_deref());
    named.extend(manifest.acts.as_deref());
    named
}

/// Every file the package is made of, for `cargo:rerun-if-changed`: the manifest first, then the files it names, each
/// once. When the manifest cannot be read, only the manifest is listed.
pub fn inputs(dir: &Path) -> Vec<PathBuf> {
    let mut files = vec![dir.join(MANIFEST)];
    let Ok(text) = fs::read_to_string(&files[0]) else { return files };
    let Ok(manifest) = parse::<Manifest>(MANIFEST, &text) else { return files };
    for rel in named_files(&manifest) {
        let path = dir.join(rel);
        if !files.contains(&path) {
            files.push(path);
        }
    }
    files
}
