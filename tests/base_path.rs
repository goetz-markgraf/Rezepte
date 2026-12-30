use axum::body::Body;
use axum::http::{Request, Response, StatusCode};
use http_body_util::BodyExt;
use rezepte::{create_pool, create_router, Config};
use tower::ServiceExt;

async fn setup_test_app() -> (axum::Router, tempfile::NamedTempFile) {
    setup_test_app_with_base_path("/rezepte").await
}

async fn setup_test_app_with_base_path(base_path: &str) -> (axum::Router, tempfile::NamedTempFile) {
    let temp_file = tempfile::NamedTempFile::new().unwrap();
    let db_url = format!("sqlite:{}", temp_file.path().to_str().unwrap());
    let pool = create_pool(&db_url).await.unwrap();
    let mut config = Config::from_env();
    config.app_base_path = base_path.to_string();
    let app = create_router(pool, config);
    (app, temp_file)
}

async fn get(app: axum::Router, uri: &str) -> Response<Body> {
    app.oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn response_body(response: Response<Body>) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

async fn post_form(app: axum::Router, uri: &str, form: &str) -> Response<Body> {
    app.oneshot(
        Request::builder()
            .method("POST")
            .uri(uri)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(Body::from(form.to_string()))
            .unwrap(),
    )
    .await
    .unwrap()
}

async fn create_test_recipe(app: &axum::Router) -> i64 {
    let response = post_form(
        app.clone(),
        "/rezepte/recipes",
        "title=Test%20Rezept&categories=Mittagessen",
    )
    .await;
    let location = response
        .headers()
        .get("location")
        .unwrap()
        .to_str()
        .unwrap();
    location
        .trim_start_matches("/rezepte/recipes/")
        .parse()
        .unwrap()
}

async fn create_test_saved_filter(app: &axum::Router) {
    post_form(
        app.clone(),
        "/rezepte/saved-filters",
        "name=Brot-Ideen&query_string=kategorie%3DBrot",
    )
    .await;
}

#[tokio::test]
async fn serves_recipe_list_under_configured_base_path() {
    // Given: Die Anwendung ist unter /rezepte konfiguriert
    let (app, _temp) = setup_test_app().await;

    // When: Die Rezeptliste unter /rezepte/ aufgerufen wird
    let response = get(app, "/rezepte/").await;

    // Then: Die Rezeptliste wird erfolgreich ausgeliefert
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response_body(response).await.contains("<h1>Rezepte</h1>"));
}

#[tokio::test]
async fn redirects_bare_base_path_and_preserves_query() {
    // Given: Die Anwendung ist unter /rezepte konfiguriert
    let (app, _temp) = setup_test_app().await;

    // When: Der Basispfad ohne abschließenden Slash und mit Query aufgerufen wird
    let response = get(app, "/rezepte?q=pasta").await;

    // Then: Die Weiterleitung enthält Präfix und Query
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        response.headers().get("location").unwrap(),
        "/rezepte/?q=pasta"
    );
}

#[tokio::test]
async fn serves_health_and_static_assets_under_base_path() {
    // Given: Die Anwendung ist unter /rezepte konfiguriert
    let (app, _temp) = setup_test_app().await;

    // When: Healthcheck und Stylesheet unter dem Präfix aufgerufen werden
    let health = get(app.clone(), "/rezepte/health").await;
    let stylesheet = get(app, "/rezepte/static/css/app.css").await;

    // Then: Beide internen Routen sind unter dem Präfix erreichbar
    assert_eq!(health.status(), StatusCode::OK);
    assert_eq!(response_body(health).await, "OK");
    assert_eq!(stylesheet.status(), StatusCode::OK);
}

#[tokio::test]
async fn does_not_serve_application_at_root_when_base_path_is_configured() {
    // Given: Die Anwendung ist ausschließlich unter /rezepte konfiguriert
    let (app, _temp) = setup_test_app().await;

    // When: Die bisherige Root-URL aufgerufen wird
    let response = get(app, "/").await;

    // Then: Die Anwendung antwortet dort nicht mehr
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn recipe_list_prefixes_assets_navigation_forms_filters_and_javascript() {
    // Given: Die Anwendung ist unter /rezepte konfiguriert und ein Filter ist aktiv
    let (app, _temp) = setup_test_app().await;

    // When: Eine gefilterte Rezeptliste gerendert wird
    let response = get(app, "/rezepte/?q=pasta&kategorie=Brot").await;
    let body = response_body(response).await;

    // Then: Alle application-eigenen URLs enthalten genau ein Präfix
    assert!(
        body.contains("href=\"/rezepte/static/css/app.css\""),
        "{body}"
    );
    assert!(body.contains("src=\"/rezepte/static/htmx.js\""), "{body}");
    assert!(body.contains("href=\"/rezepte/recipes/new\""), "{body}");
    assert!(body.contains("action=\"/rezepte/\""), "{body}");
    assert!(body.contains("hx-get=\"/rezepte/\""), "{body}");
    assert!(body.contains("href=\"/rezepte/?"), "{body}");
    assert!(body.contains("action=\"/rezepte/saved-filters\""), "{body}");
    assert!(
        body.contains(r#"window.location.href = "/rezepte" + '/';"#),
        "{body}"
    );
    assert!(!body.contains("/rezepte/rezepte/"), "{body}");
}

#[tokio::test]
async fn recipe_form_prefixes_action_htmx_cancel_and_javascript_urls() {
    // Given: Die Anwendung ist unter /rezepte konfiguriert
    let (app, _temp) = setup_test_app().await;

    // When: Das Formular für ein neues Rezept gerendert wird
    let response = get(app, "/rezepte/recipes/new").await;
    let body = response_body(response).await;

    // Then: Formular, Duplikatprüfung, Abbrechen und JavaScript bleiben im Präfix
    assert!(body.contains("action=\"/rezepte/recipes\""), "{body}");
    assert!(
        body.contains("hx-get=\"/rezepte/recipes/check-duplicate\""),
        "{body}"
    );
    assert!(body.contains("href=\"/rezepte/\""), "{body}");
    assert!(
        body.contains(r#"indicatorLink.href = "/rezepte" + '/recipes/' + plannedRecipe.id;"#),
        "{body}"
    );
}

#[tokio::test]
async fn inline_javascript_serializes_special_character_base_paths_as_json() {
    // Given: Der akzeptierte Basispfad enthält Zeichen mit HTML- und JavaScript-Sonderbedeutung
    let base_path = "/rezepte&archiv's";
    let (app, _temp) = setup_test_app_with_base_path(base_path).await;

    // When: Listen-, Formular- und Löschbestätigungsseite gerendert werden
    let index = get(app.clone(), &format!("{base_path}/")).await;
    let index_body = response_body(index).await;
    let form = get(app.clone(), &format!("{base_path}/recipes/new")).await;
    let form_body = response_body(form).await;
    let created = post_form(
        app.clone(),
        &format!("{base_path}/recipes"),
        "title=Test%20Rezept&categories=Mittagessen",
    )
    .await;
    assert_eq!(created.status(), StatusCode::SEE_OTHER);
    let confirmation = get(app, &format!("{base_path}/recipes/1/confirm-delete")).await;
    let confirmation_body = response_body(confirmation).await;

    // Then: Die Skripte enthalten JSON-Strings statt nicht dekodierter HTML-Entities
    assert!(
        index_body.contains(r#"window.location.href = "/rezepte\u0026archiv\u0027s" + '/';"#),
        "{index_body}"
    );
    assert!(
        form_body.contains(
            r#"indicatorLink.href = "/rezepte\u0026archiv\u0027s" + '/recipes/' + plannedRecipe.id;"#
        ),
        "{form_body}"
    );
    assert!(
        confirmation_body
            .contains(r#"window.location.href = "/rezepte\u0026archiv\u0027s" + '/recipes/1';"#),
        "{confirmation_body}"
    );
}

#[tokio::test]
async fn create_recipe_redirects_to_prefixed_detail_url() {
    // Given: Die Anwendung ist unter /rezepte konfiguriert
    let (app, _temp) = setup_test_app().await;

    // When: Ein Rezept über den präfixierten Endpunkt erstellt wird
    let response = post_form(
        app,
        "/rezepte/recipes",
        "title=Test%20Rezept&categories=Mittagessen",
    )
    .await;

    // Then: Der Redirect zeigt auf die präfixierte Detailseite
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        response.headers().get("location").unwrap(),
        "/rezepte/recipes/1"
    );
}

#[tokio::test]
async fn detail_and_update_use_prefixed_urls() {
    // Given: Unter /rezepte existiert ein Rezept
    let (app, _temp) = setup_test_app().await;
    let id = create_test_recipe(&app).await;

    // When: Detailseite und Update-Endpunkt aufgerufen werden
    let detail = get(app.clone(), &format!("/rezepte/recipes/{id}?success=1")).await;
    let detail_body = response_body(detail).await;
    let update = post_form(
        app,
        &format!("/rezepte/recipes/{id}"),
        "title=Updated&categories=Brot",
    )
    .await;

    // Then: Detail-links und Update-Redirect bleiben im Präfix
    assert!(
        detail_body.contains(&format!("href=\"/rezepte/recipes/{id}/edit\"")),
        "{detail_body}"
    );
    assert!(
        detail_body.contains(&format!("href=\"/rezepte/recipes/{id}/confirm-delete\"")),
        "{detail_body}"
    );
    assert_eq!(update.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        update.headers().get("location").unwrap(),
        &format!("/rezepte/recipes/{id}?success=1")
    );
}

#[tokio::test]
async fn delete_confirmation_and_redirect_use_prefixed_urls() {
    // Given: Unter /rezepte existiert ein Rezept
    let (app, _temp) = setup_test_app().await;
    let id = create_test_recipe(&app).await;

    // When: Bestätigungsseite und Delete-Endpunkt aufgerufen werden
    let confirmation = get(
        app.clone(),
        &format!("/rezepte/recipes/{id}/confirm-delete"),
    )
    .await;
    let confirmation_body = response_body(confirmation).await;
    let delete = post_form(app, &format!("/rezepte/recipes/{id}/delete"), "").await;

    // Then: Formular, JavaScript und Redirect bleiben im Präfix
    assert!(
        confirmation_body.contains(&format!("action=\"/rezepte/recipes/{id}/delete\"")),
        "{confirmation_body}"
    );
    assert!(
        confirmation_body.contains(&format!(
            r#"window.location.href = "/rezepte" + '/recipes/{id}';"#
        )),
        "{confirmation_body}"
    );
    assert_eq!(delete.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        delete.headers().get("location").unwrap(),
        "/rezepte/?deleted=Test%20Rezept"
    );
}

#[tokio::test]
async fn saved_filter_success_and_rendered_urls_use_base_path() {
    // Given: Die Anwendung ist unter /rezepte konfiguriert
    let (app, _temp) = setup_test_app().await;

    // When: Ein Filter gespeichert und anschließend die Liste gerendert wird
    let save = post_form(
        app.clone(),
        "/rezepte/saved-filters",
        "name=Brot-Ideen&query_string=kategorie%3DBrot",
    )
    .await;
    let index = get(app, "/rezepte/").await;
    let body = response_body(index).await;

    // Then: Redirect, Filterlink und Löschaktionen bleiben im Präfix
    assert_eq!(save.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        save.headers().get("location").unwrap(),
        "/rezepte/?kategorie=Brot"
    );
    assert!(body.contains("href=\"/rezepte/?kategorie=Brot\""), "{body}");
    assert!(
        body.contains("action=\"/rezepte/saved-filters/1/delete\""),
        "{body}"
    );
    assert!(
        body.contains("hx-post=\"/rezepte/saved-filters/1/delete\""),
        "{body}"
    );
}

#[tokio::test]
async fn saved_filter_validation_and_duplicate_redirects_use_base_path() {
    // Given: Die Anwendung ist unter /rezepte konfiguriert
    let (app, _temp) = setup_test_app().await;

    // When: Ein ungültiger und danach ein doppelter Filtername gesendet werden
    let invalid = post_form(
        app.clone(),
        "/rezepte/saved-filters",
        "name=&query_string=kategorie%3DBrot",
    )
    .await;
    create_test_saved_filter(&app).await;
    let duplicate = post_form(
        app,
        "/rezepte/saved-filters",
        "name=Brot-Ideen&query_string=kategorie%3DKuchen",
    )
    .await;

    // Then: Beide Fehler-Redirects enthalten Präfix und ihren Query-Parameter
    let invalid_location = invalid.headers().get("location").unwrap().to_str().unwrap();
    assert!(
        invalid_location.starts_with("/rezepte/?"),
        "{invalid_location}"
    );
    assert!(
        invalid_location.contains("save_error=ungueltig"),
        "{invalid_location}"
    );
    let duplicate_location = duplicate
        .headers()
        .get("location")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(
        duplicate_location.starts_with("/rezepte/?"),
        "{duplicate_location}"
    );
    assert!(
        duplicate_location.contains("save_error=duplikat"),
        "{duplicate_location}"
    );
}

#[tokio::test]
async fn saved_filter_delete_fallback_redirects_to_prefixed_root() {
    // Given: Unter /rezepte existiert ein gespeicherter Filter
    let (app, _temp) = setup_test_app().await;
    create_test_saved_filter(&app).await;

    // When: Der Filter ohne HTMX gelöscht wird
    let response = post_form(app, "/rezepte/saved-filters/1/delete", "").await;

    // Then: Der Fallback-Redirect zeigt auf /rezepte/
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(response.headers().get("location").unwrap(), "/rezepte/");
}

#[tokio::test]
async fn merge_form_and_redirect_use_base_path() {
    // Given: Unter /rezepte existieren zwei Rezepte
    let (app, _temp) = setup_test_app().await;
    let source_id = create_test_recipe(&app).await;
    let target_id = create_test_recipe(&app).await;

    // When: Merge-Formular und Merge-Endpunkt aufgerufen werden
    let form = get(
        app.clone(),
        &format!("/rezepte/recipes/merge?source={source_id}&target={target_id}"),
    )
    .await;
    let body = response_body(form).await;
    let merge = post_form(
        app,
        "/rezepte/recipes/merge",
        &format!("source_id={source_id}&target_id={target_id}"),
    )
    .await;

    // Then: Formular, Abbrechen-link und Redirect bleiben im Präfix
    assert!(body.contains("action=\"/rezepte/recipes/merge\""), "{body}");
    assert!(
        body.contains("href=\"/rezepte/recipes/duplicates\""),
        "{body}"
    );
    assert_eq!(merge.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        merge.headers().get("location").unwrap(),
        &format!("/rezepte/recipes/{target_id}?success=1")
    );
}

#[tokio::test]
async fn search_and_category_filters_return_the_expected_recipes_under_base_path() {
    // Given: Unter /rezepte existieren Rezepte in zwei verschiedenen Kategorien
    let (app, _temp) = setup_test_app().await;
    for form in [
        "title=Pasta+Spezial&categories=Mittagessen",
        "title=Fladenbrot+Spezial&categories=Brot",
    ] {
        let response = post_form(app.clone(), "/rezepte/recipes", form).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
    }

    // When: Volltextsuche und Kategoriefilter unabhängig voneinander aufgerufen werden
    let search = get(app.clone(), "/rezepte/?q=Pasta").await;
    let search_body = response_body(search).await;
    let category = get(app, "/rezepte/?kategorie=Brot").await;
    let category_body = response_body(category).await;

    // Then: Beide Abläufe filtern fachlich korrekt und bleiben im Präfix
    assert!(
        search_body.contains("<h2>Pasta Spezial</h2>"),
        "{search_body}"
    );
    assert!(
        !search_body.contains("<h2>Fladenbrot Spezial</h2>"),
        "{search_body}"
    );
    assert!(
        category_body.contains("<h2>Fladenbrot Spezial</h2>"),
        "{category_body}"
    );
    assert!(
        !category_body.contains("<h2>Pasta Spezial</h2>"),
        "{category_body}"
    );
    assert!(
        category_body.contains("href=\"/rezepte/recipes/2\""),
        "{category_body}"
    );
}

#[tokio::test]
async fn duplicate_check_returns_prefixed_html_fragment_and_detail_link() {
    // Given: Unter /rezepte existiert ein Rezept mit bekanntem Titel
    let (app, _temp) = setup_test_app().await;
    let id = create_test_recipe(&app).await;

    // When: Der HTMX-Endpunkt für die Duplikatprüfung aufgerufen wird
    let response = get(app, "/rezepte/recipes/check-duplicate?title=Test%20Rezept").await;
    let status = response.status();
    let body = response_body(response).await;

    // Then: Das geladene Fragment und sein Detail-Link verwenden das Präfix
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("Ähnliche Rezepte gefunden"), "{body}");
    assert!(
        body.contains(&format!("href=\"/rezepte/recipes/{id}\"")),
        "{body}"
    );
    assert!(!body.contains("href=\"/recipes/"), "{body}");
}

#[tokio::test]
async fn root_mode_keeps_existing_unprefixed_urls() {
    // Given: Die Anwendung ist ohne Basispfad konfiguriert
    let (app, _temp) = setup_test_app_with_base_path("").await;

    // When: Die Rezeptliste unter / gerendert wird
    let response = get(app, "/").await;
    let status = response.status();
    let body = response_body(response).await;

    // Then: Die bisherigen URLs bleiben unverändert
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("href=\"/static/css/app.css\""), "{body}");
    assert!(body.contains("href=\"/recipes/new\""), "{body}");
    assert!(body.contains("action=\"/\""), "{body}");
    assert!(!body.contains("href=\"/rezepte"), "{body}");
}
