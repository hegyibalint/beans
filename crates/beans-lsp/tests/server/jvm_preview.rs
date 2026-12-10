use beans_core::location::{Location, ResourcePath};
use beans_engine::storage as engine_storage;
use beans_platform_jvm::storage as jvm_storage;
use beans_testing::{TempDir, support::class_model};
use lsp_server::Notification;
use serde_json::json;

use super::*;

const CONTENT: &str = "workspace/textDocumentContent";

#[test]
fn definition_uri_opens_the_exact_indexed_class_without_reading_the_artifact() {
    let root = TempDir::new();
    let mut params = initialize_params(root.root());
    params["capabilities"] = json!({"textDocument": {"definition": {"linkSupport": true}}});
    let mut client = Client::default();
    assert!(request(&mut client, "initialize", params).error.is_none());

    let artifact = root.path("wow!/lib/modules");
    let location = Location::Filesystem(
        ResourcePath::new(&artifact).member("/java.base/java/lang/String.class"),
    );
    let mut connection = engine_storage::open(&root.path(".beans/models")).unwrap();
    let transaction = connection.transaction().unwrap();
    jvm_storage::store(&class_model("java/lang/String"), &location, &transaction).unwrap();
    transaction.commit().unwrap();

    let source = "untitled:Use.java";
    client.notify(Notification::new(
        "textDocument/didOpen".into(),
        json!({"textDocument": {
            "uri": source, "languageId": "java", "version": 1,
            "text": "class Use { String value; }"
        }}),
    ));
    let response = request(
        &mut client,
        "textDocument/definition",
        json!({"textDocument": {"uri": source}, "position": {"line": 0, "character": 13}}),
    );
    let uri = location.to_uri().unwrap();
    assert!(uri.ends_with("/wow!!/lib/modules!//java.base/java/lang/String.class"));
    assert_eq!(
        response.result,
        Some(json!([{
            "originSelectionRange": {"start": {"line": 0, "character": 12}, "end": {"line": 0, "character": 18}},
            "targetUri": uri,
            "targetRange": {"start": {"line": 2, "character": 0}, "end": {"line": 3, "character": 1}},
            "targetSelectionRange": {"start": {"line": 2, "character": 13}, "end": {"line": 2, "character": 19}}
        }]))
    );

    // Opening the link must not redo name resolution if another copy appears.
    let mut duplicate = class_model("java/lang/String");
    duplicate.superclass = Some("example/Other".into());
    let transaction = connection.transaction().unwrap();
    jvm_storage::store(
        &duplicate,
        &Location::from_file_path(root.path("other/String.class")),
        &transaction,
    )
    .unwrap();
    transaction.commit().unwrap();
    assert!(!artifact.exists());
    let result = request(
        &mut client,
        CONTENT,
        json!({"uri": uri.replace('!', "%21")}),
    );
    assert_eq!(
        result.result,
        Some(json!({"text": "package java.lang;\n\npublic class String {\n}\n"}))
    );
}

#[test]
fn missing_indexed_preview_is_distinct_from_an_invalid_uri() {
    let (_root, mut client) = server();
    assert_error(
        request(
            &mut client,
            CONTENT,
            json!({"uri": "beans:/jdk/lib/modules!//java.base/java/lang/String.class"}),
        ),
        ErrorCode::RequestFailed,
    );
    for params in [
        Value::Null,
        json!({"uri": 12}),
        json!({"uri": "file:///java/lang/String.class"}),
        json!({"uri": "untitled:Example.java"}),
        json!({"uri": "beans://artifact/java/lang/String.class"}),
        json!({"uri": "beans:/jdk/lib/modules!/"}),
        json!({"uri": "beans:/jdk/lib/modules!?snapshot=1"}),
        json!({"uri": "beans:/jdk/lib/modules!//java.base/java/lang/String.class#fragment"}),
        json!({"uri": "beans:/java/lang/%FF.class"}),
    ] {
        assert_error(
            request(&mut client, CONTENT, params),
            ErrorCode::InvalidParams,
        );
    }
}
