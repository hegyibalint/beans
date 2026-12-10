use beans_core::{
    artifact_sources::ArtifactSources, classpath::Classpath, location::Location,
    location_match::LocationMatcher, module::Module, resource_filter::ResourceFilter,
};

#[test]
fn matches_sources_through_classpath_artifacts() {
    let modules = modules(
        &["/producer/artifact"],
        &[("/producer/artifact", "/producer/source")],
    );
    let candidate = Location::from_file_path("/producer/source");

    assert_eq!(
        LocationMatcher::new(&modules)
            .routes(&Location::from_file_path("/consumer/input"), &candidate),
        vec![Some(Location::from_file_path("/producer/artifact"))]
    );
}

#[test]
fn preserves_multiple_paths_to_the_same_source() {
    let modules = modules(
        &["/producer/artifact-a", "/producer/artifact-b"],
        &[
            ("/producer/artifact-a", "/producer/source"),
            ("/producer/artifact-b", "/producer/source"),
        ],
    );
    let candidate = Location::from_file_path("/producer/source");

    assert_eq!(
        LocationMatcher::new(&modules)
            .routes(&Location::from_file_path("/consumer/input"), &candidate),
        vec![
            Some(Location::from_file_path("/producer/artifact-a")),
            Some(Location::from_file_path("/producer/artifact-b")),
        ]
    );
}

#[test]
fn preserves_direct_access_alongside_artifact_routes() {
    let modules = modules(
        &["/producer/source", "/producer/artifact"],
        &[("/producer/artifact", "/producer/source")],
    );

    assert_eq!(
        LocationMatcher::new(&modules).routes(
            &Location::from_file_path("/consumer/input"),
            &Location::from_file_path("/producer/source"),
        ),
        vec![None, Some(Location::from_file_path("/producer/artifact")),]
    );
}

#[test]
fn repeated_entries_and_associations_do_not_duplicate_routes() {
    let modules = modules(
        &["/producer/artifact", "/producer/artifact"],
        &[
            ("/producer/artifact", "/producer/source"),
            ("/producer/artifact", "/producer/source"),
        ],
    );

    assert_eq!(
        LocationMatcher::new(&modules).routes(
            &Location::from_file_path("/consumer/input"),
            &Location::from_file_path("/producer/source"),
        ),
        vec![Some(Location::from_file_path("/producer/artifact"))]
    );
}

#[test]
fn associations_do_not_admit_unconsumed_artifacts_or_unassociated_sources() {
    let modules = modules(
        &["/producer/artifact"],
        &[
            ("/producer/artifact", "/producer/source"),
            ("/other/artifact", "/other/source"),
        ],
    );
    let matcher = LocationMatcher::new(&modules);
    let request = Location::from_file_path("/consumer/input");

    for path in ["/other/source", "/producer/private"] {
        assert!(
            !matcher.admits(&request, &Location::from_file_path(path)),
            "{path}"
        );
    }
}

#[test]
fn restrictions_hide_every_route_when_no_classpath_matches() {
    let modules = modules(&[], &[]);
    let request = Location::from_file_path("/consumer/input");

    assert!(
        !LocationMatcher::new(&modules)
            .admits(&request, &Location::from_file_path("/producer/source"))
    );
}

fn modules(classpath: &[&str], associations: &[(&str, &str)]) -> Vec<Module> {
    let consumer = Module {
        classpaths: vec![Classpath {
            inputs: vec![ResourceFilter::file("/consumer/input")],
            entries: Some(classpath.iter().map(ResourceFilter::file).collect()),
        }],
        artifact_sources: vec![],
    };
    let producer = Module {
        classpaths: vec![],
        artifact_sources: associations
            .iter()
            .map(|(artifact, source)| ArtifactSources {
                artifacts: vec![Location::from_file_path(*artifact)],
                sources: vec![ResourceFilter::file(source)],
            })
            .collect(),
    };
    vec![consumer, producer]
}
