use super::*;
use crate::player::{arguments, Options, Report};
use serde_json::json;
use std::{
    env, thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::RECT,
    UI::{
        Input::KeyboardAndMouse::{IsWindowEnabled, VK_ESCAPE, VK_RETURN},
        WindowsAndMessaging::{
            GetClientRect, GetParent, GetWindowLongW, PostMessageW, GWL_STYLE, WHEEL_DELTA,
            WM_KEYDOWN, WM_KEYUP, WM_MOUSEWHEEL, WS_CHILD, WS_VISIBLE,
        },
    },
};

fn wait_for(mut ready: impl FnMut() -> bool, step: &str) {
    let start = Instant::now();
    while !ready() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "Tiempo agotado al {step}"
        );
        thread::sleep(Duration::from_millis(25));
    }
}

fn child_visible(hwnd: isize) -> bool {
    unsafe { GetWindowLongW(hwnd as _, GWL_STYLE) as u32 & WS_VISIBLE != 0 }
}

fn check(w: &WebviewWindow) {
    let video = env::var("CANDYPLAY_TEST_VIDEO").unwrap();
    let session = Session::new(&env::temp_dir()).unwrap();
    let opts: Options = serde_json::from_value(json!({
        "resume": false, "fullscreen": false, "remember": true, "smooth": false,
        "subtitleSize": 50, "subtitleColor": "#ffffff", "subtitleBorder": "#000000",
        "subtitleBack": false, "subtitleStyle": true, "volume": 0, "speed": 1,
        "size":100, "hide":3, "seek":10, "accent":"#ff79a6", "controls":["full"], "keys":{"quit":"q"},
        "audio":"jpn", "subs":"spa", "scale":"off", "thumbs":"off"
    }))
    .unwrap();
    let mut cmd = session
        .command(&json!({
            "opts":opts, "title":"Prueba", "label":"E1", "path":video, "smooth":false
        }))
        .unwrap();
    arguments(&mut cmd, &opts, false, false);
    cmd.args([
        "--ao=null",
        "--pause",
        "--no-media-controls",
        "--no-input-media-keys",
        "--log-file=run.log",
    ]);
    let parent = w.hwnd().unwrap().0 as isize;
    // La ventana sin bordes también tiene un hijo de Tauri que gestiona el redimensionado.
    let library = unsafe {
        FindWindowExW(
            parent as _,
            std::ptr::null_mut(),
            windows_sys::core::w!("WRY_WEBVIEW"),
            std::ptr::null(),
        )
    } as isize;
    assert_ne!(library, 0);
    assert!(child_visible(library));
    let mut player = Player::start(w, cmd, Path::new(&video), false).unwrap();
    let log = || {
        String::from_utf8_lossy(&session.bytes("run.log").unwrap_or_default())
            .lines()
            .filter(|line| line.contains("[e]") || line.contains("[f]"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    wait_for(
        || {
            assert!(
                player.child.try_wait().unwrap().is_none(),
                "mpv terminó: {}",
                log()
            );
            session.read::<Report>("status.json").is_some()
        },
        "abrir el vídeo",
    );
    let child = video_child(parent, player.child.id()).expect("superficie de vídeo integrada");
    assert_eq!(unsafe { GetParent(child as _) } as isize, parent);
    assert_ne!(
        unsafe { GetWindowLongW(child as _, GWL_STYLE) } as u32 & WS_CHILD,
        0
    );
    assert!(!child_visible(library));
    assert!(child_visible(child));
    // PostMessageW llega incluso a una ventana deshabilitada. Windows no le
    // entregaría los clics ni permitiría darle el foco para recibir teclas.
    player.update(&session).unwrap();
    assert_ne!(unsafe { IsWindowEnabled(child as _) }, 0, "mpv sin entrada");
    unsafe {
        PostMessageW(child as _, WM_MOUSEWHEEL, (WHEEL_DELTA as usize) << 16, 0);
    }
    wait_for(
        || {
            session
                .read::<Report>("status.json")
                .is_some_and(|r| r.volume == 5.)
        },
        "subir el volumen con la rueda del ratón",
    );
    for (width, height) in [(960, 540), (880, 600)] {
        w.set_size(PhysicalSize::new(width, height)).unwrap();
        wait_for(
            || {
                let mut rect = RECT::default();
                unsafe {
                    GetClientRect(child as _, &mut rect);
                }
                rect.right == width as i32 && rect.bottom == height as i32
            },
            "redimensionar el vídeo",
        );
    }
    let original = w.inner_size().unwrap();
    for floating in [true, false] {
        session
            .write(
                "window.json",
                &json!({
                    "fullscreen":false, "floating":floating, "aspect":16./9.
                }),
            )
            .unwrap();
        player.update(&session).unwrap();
        assert_eq!(w.is_always_on_top().unwrap(), floating);
        assert_eq!(w.inner_size().unwrap() == original, !floating);
    }
    // Solo a la superficie oculta de este test, sin enviar teclas al escritorio.
    let key = |vk: u16| unsafe {
        PostMessageW(child as _, WM_KEYDOWN, vk as usize, 1);
        PostMessageW(child as _, WM_KEYUP, vk as usize, 0xc0000001);
    };
    for (vk, fullscreen) in [(VK_RETURN, true), (VK_ESCAPE, false)] {
        key(vk);
        wait_for(
            || {
                player.update(&session).unwrap();
                w.is_fullscreen().unwrap() == fullscreen
            },
            "alternar pantalla completa desde Lua",
        );
    }
    assert_eq!(w.inner_size().unwrap(), original);
    key(VK_ESCAPE);
    wait_for(|| player.child.try_wait().unwrap().is_some(), "cerrar mpv");
    assert!(log().is_empty(), "{}", log());
    drop(player);
    wait_for(|| child_visible(library), "restaurar la biblioteca");
    assert_eq!(w.hwnd().unwrap().0 as isize, parent);
}

#[test]
#[ignore = "Requiere WebView2, mpv y un archivo de prueba en CANDYPLAY_TEST_VIDEO"]
fn video_en_la_misma_ventana() {
    let mut context = tauri::generate_context!();
    context.config_mut().app.windows.clear();
    let app = tauri::Builder::default()
        .any_thread()
        .setup(|app| {
            let w = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::External("about:blank".parse()?),
            )
            .visible(false)
            .focused(false)
            .incognito(true)
            .decorations(false)
            .build()?;
            let handle = app.handle().clone();
            thread::spawn(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(&w)));
                handle.exit(i32::from(result.is_err()));
            });
            Ok(())
        })
        .build(context)
        .unwrap();
    assert_eq!(app.run_return(|_, _| {}), 0);
}
