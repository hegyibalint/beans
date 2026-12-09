use super::{find_type_declaration, raw_type, type_parameters};
use beans_lang_java::{lower_into, model::references::TypeBound};

#[test]
fn zero_one_and_two_type_parameters_are_preserved() {
    let file = lower_into("class Zero {} class One<T> {} class Two<T, U> {}");

    for (name, expected) in [
        ("Zero", [].as_slice()),
        ("One", ["T"].as_slice()),
        ("Two", ["T", "U"].as_slice()),
    ] {
        let names: Vec<_> = type_parameters(&file, find_type_declaration(&file, name).index)
            .into_iter()
            .map(|parameter| parameter.name.value().as_str())
            .collect();
        assert_eq!(names, expected, "{name}");
    }
}

#[test]
fn type_parameter_names_preserve_their_identifier_spans() {
    use beans_core::ranges::ByteRange;

    let text = "class Example<T extends Labelled, U> {}";
    let file = lower_into(text);
    let parameters = type_parameters(&file, find_type_declaration(&file, "Example").index);

    assert_eq!(parameters.len(), 2);
    for (parameter, marker) in parameters.iter().zip(["<T", ", U"]) {
        let start = text.find(marker).unwrap() + marker.len() - 1;
        assert_eq!(parameter.name.range(), ByteRange::new(start, start + 1));
    }
}

#[test]
fn duplicate_type_parameter_names_are_preserved() {
    let file = lower_into("class A<T, T, T> {}");
    let names: Vec<_> = type_parameters(&file, find_type_declaration(&file, "A").index)
        .into_iter()
        .map(|parameter| parameter.name.value().as_str())
        .collect();

    assert_eq!(names, ["T", "T", "T"]);
}

#[test]
fn omitted_and_intersection_bounds_preserve_their_shape() {
    let file = lower_into(
        "class Bounds<
            Unbounded,
            Single extends A,
            Pair extends A & B,
            Triple extends A & B & C
        > {}",
    );
    let parameters = type_parameters(&file, find_type_declaration(&file, "Bounds").index);

    assert_eq!(parameters[0].bounds, []);
    assert_eq!(
        parameters[1].bounds,
        [TypeBound::new_extends(raw_type(&["A"]), vec![])]
    );
    assert_eq!(
        parameters[2].bounds,
        [TypeBound::new_extends(
            raw_type(&["A"]),
            vec![raw_type(&["B"])]
        )]
    );
    assert_eq!(
        parameters[3].bounds,
        [TypeBound::new_extends(
            raw_type(&["A"]),
            vec![raw_type(&["B"]), raw_type(&["C"])],
        )]
    );
}

#[test]
fn annotations_do_not_obscure_a_type_parameter_bound() {
    let file = lower_into("class C<T extends @Marker package.Bound> {}");
    let parameters = type_parameters(&file, find_type_declaration(&file, "C").index);

    assert_eq!(
        parameters[0].bounds,
        [TypeBound::new_extends(
            raw_type(&["package", "Bound"]),
            vec![]
        )]
    );
}

#[test]
fn type_parameters_are_declaration_children_in_source_order() {
    let file = lower_into("class Example<T, U> { class Member {} }");
    let example = find_type_declaration(&file, "Example");
    let children: Vec<_> = file.iter_children(example.index).collect();

    assert_eq!(children.len(), 3, "two parameters and one member type");
    assert_eq!(
        children[0]
            .node
            .kind()
            .as_type_parameter()
            .map(|parameter| parameter.name.value().as_str()),
        Some("T")
    );
    assert_eq!(
        children[1]
            .node
            .kind()
            .as_type_parameter()
            .map(|parameter| parameter.name.value().as_str()),
        Some("U")
    );
    assert!(children[2].node.kind().as_type().is_some());
}
