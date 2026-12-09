use crate::{location::Location, module::Module};

/// Matches candidate locations within the requesting resource's compilation environment.
pub struct LocationMatcher<'a> {
    modules: &'a [Module],
}

impl<'a> LocationMatcher<'a> {
    pub fn new(modules: &'a [Module]) -> Self {
        Self { modules }
    }

    /// Returns one route per admitted path; an empty result hides the candidate.
    /// `None` is a direct route, `Some` is the artifact admitting access.
    pub fn routes(&self, request: &Location, candidate: &Location) -> Vec<Option<Location>> {
        // Select classpaths by ownership of the requesting resource.
        let classpaths: Vec<_> = self
            .modules
            .iter()
            .flat_map(|module| &module.classpaths)
            .filter(|classpath| classpath.inputs.iter().any(|input| input.contains(request)))
            .collect();

        // Collect every admitted artifact path without widening through producer classpaths.
        let mut direct = classpaths.is_empty();
        let mut artifacts = Vec::new();
        for classpath in &classpaths {
            let Some(entries) = &classpath.entries else {
                direct = true;
                continue;
            };
            if classpath
                .inputs
                .iter()
                .chain(entries)
                .any(|filter| filter.contains(candidate))
            {
                direct = true;
            }

            for association in self
                .modules
                .iter()
                .flat_map(|module| &module.artifact_sources)
            {
                if !association
                    .sources
                    .iter()
                    .any(|filter| filter.contains(candidate))
                {
                    continue;
                }
                for artifact in &association.artifacts {
                    if entries.iter().any(|entry| entry.contains(artifact))
                        && !artifacts.contains(artifact)
                    {
                        artifacts.push(artifact.clone());
                    }
                }
            }
        }

        // Preserve direct access separately from each intermediate artifact.
        let mut routes = Vec::new();
        if direct {
            routes.push(None);
        }
        routes.extend(artifacts.into_iter().map(Some));
        routes
    }

    pub fn admits(&self, request: &Location, candidate: &Location) -> bool {
        !self.routes(request, candidate).is_empty()
    }
}
