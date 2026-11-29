use serde::Deserialize;
use std::collections::HashMap;

type CatalogEntries = HashMap<String, String>;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum DefaultCatalog {
    WithSettings { entries: CatalogEntries },
    Entries(CatalogEntries),
}

impl DefaultCatalog {
    fn entries(&self) -> &CatalogEntries {
        match self {
            Self::WithSettings { entries } | Self::Entries(entries) => entries,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PnpmCatalogs {
    catalog: Option<DefaultCatalog>,
    catalogs: HashMap<String, CatalogEntries>,
}

impl PnpmCatalogs {
    pub fn resolve(&self, catalog: &str, dependency: &str) -> Option<&str> {
        let entries = match catalog {
            "" | "default" => self
                .catalog
                .as_ref()
                .map(DefaultCatalog::entries)
                .or_else(|| self.catalogs.get("default")),
            name => self.catalogs.get(name),
        }?;
        entries.get(dependency).map(String::as_str)
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PnpmWorkspace {
    pub packages: Vec<String>,
    #[serde(flatten)]
    pub catalogs: PnpmCatalogs,
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn resolves_default_catalog_forms() {
        for yaml in [
            "catalog: {react: ^19.0.0}",
            "catalogs: {default: {react: ^19.0.0}}",
            "catalog: {mode: strict, entries: {react: ^19.0.0}}",
        ] {
            let workspace: PnpmWorkspace = serde_yaml::from_str(yaml).unwrap();
            assert_eq!(workspace.catalogs.resolve("", "react"), Some("^19.0.0"));
            assert_eq!(
                workspace.catalogs.resolve("default", "react"),
                Some("^19.0.0")
            );
            assert_eq!(workspace.catalogs.resolve("other", "react"), None);
        }
    }
}
