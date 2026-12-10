use beans_core::{
    artifact_sources::ArtifactSources,
    classpath::Classpath,
    features::hover::{HoverProvider, HoverRequest, HoverResponse},
    location::{Location, ResourcePath},
    location_match::LocationMatcher,
    module::Module,
    resource_filter::ResourceFilter,
};
use beans_lang_java::{engine::JavaLanguage, features::JavaFeatureContext, lower_into};
use beans_testing::support::class_model;

mod support;
use support::Models;

#[test]
fn jvm_type_hover_shows_its_name_and_container_location() {
    let contents = "class C { String value; }";
    let source = source_id();
    let mut models = Models::new();
    models.store(lower_into(contents), source.clone());
    let location = Location::Filesystem(
        ResourcePath::new("/jdk/lib/modules").member("java/lang/String.class"),
    );
    models.store_jvm(&class_model("java/lang/String"), &location);

    let response = hover(&models, &source, contents, contents.find("String").unwrap()).unwrap();

    assert_eq!(
        response.contents().plaintext(),
        "Type: java.lang.String\nLocated in: /jdk/lib/modules → java/lang/String.class"
    );
    assert_eq!(
        &contents[response.range().start()..response.range().end()],
        "String"
    );
}

#[test]
fn java_type_hover_shows_its_qualified_name_and_source() {
    let contents =
        "package demo; class Box<T> { class Slot {} } class C { Box<String>.Slot value; }";
    let source = Location::from_file_path("/src/demo/C.java");
    let mut models = Models::new();
    models.store(lower_into(contents), source.clone());

    for (component, name) in [("Box<String>", "demo.Box"), ("Slot value", "demo.Box.Slot")] {
        let response = hover(
            &models,
            &source,
            contents,
            contents.find(component).unwrap(),
        )
        .unwrap();
        assert_eq!(
            response.contents().plaintext(),
            format!("Type: {name}\nLocated in: /src/demo/C.java")
        );
    }
}

#[test]
fn hover_displays_the_source_and_admitting_artifact() {
    let contents = "import q.Target; class C { Target value; }";
    let source = Location::from_file_path("/workspace/C.java");
    let indexed = Location::from_file_path("/workspace/src/q/Target.java");
    let mut models = Models::new();
    models.store(lower_into(contents), source.clone());
    models.store(
        lower_into("package q; public class Target {}"),
        indexed.clone(),
    );
    let modules = [Module {
        classpaths: vec![Classpath {
            inputs: vec![ResourceFilter::file("/workspace/C.java")],
            entries: Some(vec![ResourceFilter::file("/workspace/lib/api.jar")]),
        }],
        artifact_sources: vec![ArtifactSources {
            artifacts: vec![Location::from_file_path("/workspace/lib/api.jar")],
            sources: vec![ResourceFilter::file("/workspace/src")],
        }],
    }];
    let matcher = LocationMatcher::new(&modules);

    let response = JavaLanguage::new()
        .hover(
            &JavaFeatureContext {
                connection: &models.connection,
                location_matcher: Some(&matcher),
                workspace_root: Some(std::path::Path::new("/workspace")),
            },
            &HoverRequest {
                source: &source,
                contents,
                offset: contents.rfind("Target").unwrap(),
            },
        )
        .unwrap()
        .unwrap();

    assert_eq!(
        response.contents().plaintext(),
        "Type: q.Target\nLocated in: src/q/Target.java\nVia: lib/api.jar"
    );
}

#[test]
fn hover_follows_replacement_and_removal() {
    let source = source_id();
    let mut models = Models::new();
    for (contents, expected) in [
        ("class C extends Former {}", "Former"),
        ("class C extends New {}", "New"),
    ] {
        models.store(lower_into(contents), source.clone());
        let response = hover(&models, &source, contents, 16).unwrap();
        assert_eq!(response.contents().plaintext(), expected);
    }
    models.remove(source.clone());
    assert!(hover(&models, &source, "class C extends New {}", 16).is_none());
}

#[test]
fn nested_type_argument_has_its_own_hover() {
    let contents = "class C extends Outer<String>.Inner {}";
    let mut models = Models::new();
    let source = source_id();
    models.store(lower_into(contents), source.clone());
    let offset = contents.find("String").unwrap();

    let response = hover(&models, &source, contents, offset).unwrap();

    assert_eq!(response.contents().plaintext(), "String");
    assert_eq!(
        &contents[response.range().start()..response.range().end()],
        "String"
    );
    assert!(
        hover(
            &models,
            &Location::from_file_path("C.class"),
            contents,
            offset
        )
        .is_none()
    );
}

#[test]
fn simple_type_hover_includes_its_type_arguments() {
    let contents = "class C extends Simple<Whatever> {}";
    let mut models = Models::new();
    let source = source_id();
    models.store(lower_into(contents), source.clone());

    let response = hover(&models, &source, contents, contents.find("Simple").unwrap()).unwrap();

    assert_eq!(response.contents().plaintext(), "Simple<Whatever>");
    assert_eq!(
        &contents[response.range().start()..response.range().end()],
        "Simple<Whatever>"
    );
}

#[test]
fn qualified_type_hover_includes_every_segment_and_its_arguments() {
    let contents = "class C extends Qualified<Asd>.Type<Asd2> {}";
    let mut models = Models::new();
    let source = source_id();
    models.store(lower_into(contents), source.clone());

    for (name, component) in [("Qualified", "Qualified<Asd>"), ("Type", "Type<Asd2>")] {
        let response = hover(&models, &source, contents, contents.find(name).unwrap()).unwrap();
        assert_eq!(response.contents().plaintext(), "Qualified<Asd>.Type<Asd2>");
        assert_eq!(
            &contents[response.range().start()..response.range().end()],
            component
        );
    }
    let nested = hover(&models, &source, contents, contents.find("Asd2").unwrap()).unwrap();
    assert_eq!(nested.contents().plaintext(), "Asd2");
}

#[test]
fn array_type_hover_includes_its_dimensions() {
    let contents = "class C { int[] counts; Simple<Whatever>[] values; }";
    let mut models = Models::new();
    let source = source_id();
    models.store(lower_into(contents), source.clone());

    for (name, expected, component) in [
        ("int", "int[]", "int"),
        ("Simple", "Simple<Whatever>[]", "Simple<Whatever>"),
        ("Whatever", "Whatever", "Whatever"),
    ] {
        let response = hover(&models, &source, contents, contents.find(name).unwrap()).unwrap();
        assert_eq!(response.contents().plaintext(), expected);
        assert_eq!(
            &contents[response.range().start()..response.range().end()],
            component
        );
    }
}

fn source_id() -> Location {
    Location::from_virtual_uri("untitled:Example.java")
}

fn hover(
    models: &Models,
    source: &Location,
    contents: &str,
    offset: usize,
) -> Option<HoverResponse> {
    JavaLanguage::new()
        .hover(
            &JavaFeatureContext {
                connection: &models.connection,
                location_matcher: None,
                workspace_root: None,
            },
            &HoverRequest {
                source,
                contents,
                offset,
            },
        )
        .unwrap()
}
