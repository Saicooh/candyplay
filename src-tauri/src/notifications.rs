use crate::catalog::Result;

#[tauri::command]
pub async fn notify_episode(
    window: tauri::WebviewWindow,
    title: String,
    body: String,
) -> Result<bool> {
    #[cfg(windows)]
    {
        use tauri::Manager;
        let id = window.config().identifier.clone();
        crate::run(move || show(&id, &title, &body, Some(window)).map_err(crate::catalog::err))
            .await
    }
    #[cfg(not(windows))]
    Ok(false)
}

#[cfg(windows)]
fn show(
    id: &str,
    title: &str,
    body: &str,
    window: Option<tauri::WebviewWindow>,
) -> windows::core::Result<bool> {
    use windows::{
        core::{h, HSTRING},
        Data::Xml::Dom::XmlDocument,
        Foundation::TypedEventHandler,
        UI::Notifications::{NotificationSetting, ToastNotification, ToastNotificationManager},
    };
    let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(id))?;
    // Windows can return ERROR_NOT_FOUND before the app's first toast.
    if notifier
        .Setting()
        .is_ok_and(|s| s != NotificationSetting::Enabled)
    {
        return Ok(false);
    }
    let xml = XmlDocument::new()?;
    xml.LoadXml(h!(r#"<toast><visual><binding template="ToastGeneric"><text/><text/></binding></visual></toast>"#))?;
    // Series names are plain text, including any XML metacharacters.
    let lines = xml.GetElementsByTagName(h!("text"))?;
    lines.Item(0)?.SetInnerText(&HSTRING::from(title))?;
    lines.Item(1)?.SetInnerText(&HSTRING::from(body))?;
    let toast = ToastNotification::CreateToastNotification(&xml)?;
    if let Some(window) = window {
        toast.Activated(&TypedEventHandler::new(move |_, _| {
            let _ = window.unminimize();
            let _ = window.set_focus();
            Ok(())
        }))?;
    }
    notifier.Show(&toast)?;
    Ok(true)
}

#[cfg(all(test, windows))]
#[test]
#[ignore = "shows a real test notification for the installed copy of Candyplay"]
fn installed_notification() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    assert!(show(
        config["identifier"].as_str().unwrap(),
        "Notificación de prueba",
        "Aquí verás los próximos estrenos de tus series.",
        None,
    )
    .unwrap());
}
