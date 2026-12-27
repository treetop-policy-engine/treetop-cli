use serde_json::json;
use treetop_client::{AuthorizeRequest, Group, Principal};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn check_sends_the_requested_user_namespace_and_groups() {
    let server = MockServer::start().await;
    let version = json!({
        "hash": "policy-hash", "loaded_at": "2026-08-12T00:00:00Z",
        "label_set": null, "generation": 0
    });
    Mock::given(method("POST"))
        .and(path("/api/v1/authorize"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "results": [{
                "index": 0,
                "id": "query-0",
                "status": "success",
                "result": {"decision": "Allow", "version": version, "policy_id": "allow-view"}
            }],
            "version": version, "successful": 1, "failed": 0
        })))
        .mount(&server)
        .await;

    let cases: [(&str, &[&str], &[&str]); 6] = [
        ("alice", &[], &[]),
        ("alice[admins,users]", &[], &["admins", "users"]),
        ("DNS::User::alice", &["DNS"], &[]),
        (
            "DNS::User::alice[admins,users]",
            &["DNS"],
            &["admins", "users"],
        ),
        ("User::alice[dev]", &[], &["dev"]),
        (
            "alice[group1, group2 , group3]",
            &[],
            &["group1", "group2", "group3"],
        ),
    ];
    for (principal, _, _) in cases {
        treetop_cli::app::run_from([
            "treetop-cli",
            "--server-url",
            &server.uri(),
            "check",
            "--principal",
            principal,
            "--action",
            "view",
            "--resource-type",
            "Document",
            "--resource-id",
            "doc",
        ])
        .await
        .unwrap();
    }
    let received = server.received_requests().await.unwrap();
    assert_eq!(received.len(), cases.len());
    for (request, (_, namespace, groups)) in received.iter().zip(cases) {
        let batch: AuthorizeRequest = request.body_json().unwrap();
        assert_eq!(batch.len(), 1);
        let Principal::User(user) = batch.requests()[0].request().principal() else {
            panic!("expected the CLI to check a user");
        };
        assert_eq!(user.id(), "alice");
        assert_eq!(user.namespace(), namespace);
        assert!(
            user.groups()
                .iter()
                .map(Group::id)
                .eq(groups.iter().copied())
        );
    }
}
