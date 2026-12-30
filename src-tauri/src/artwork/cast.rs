//! Load the player cast only when its panel is opened.
use super::http;
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
    thread,
};

pub(crate) enum Update {
    Names(Vec<String>),
    Photo(usize, Vec<u8>),
}

fn people(data: &Value) -> Vec<(String, String)> {
    data["data"]["Media"]["characters"]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|node| {
            let name = node["name"]["full"].as_str()?.trim();
            if name.is_empty() {
                return None;
            }
            Some((
                name.chars().take(90).collect(),
                node["image"]["medium"].as_str().unwrap_or("").to_owned(),
            ))
        })
        .take(12)
        .collect()
}

fn portrait(path: &Path) -> Option<Vec<u8>> {
    let mut reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    reader.limits(limits);
    let mut data = reader
        .decode()
        .ok()?
        .resize_to_fill(28, 38, image::imageops::FilterType::Triangle)
        .into_rgba8();
    for image::Rgba(pixel) in data.pixels_mut() {
        pixel.swap(0, 2);
        let alpha = u16::from(pixel[3]);
        for component in &mut pixel[..3] {
            *component = (u16::from(*component) * alpha / 255) as u8;
        }
    }
    Some(data.into_raw())
}

pub(crate) fn load(id: u64, dir: PathBuf) -> Receiver<Update> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let response = http::discovery_graphql(json!({
            "query":"query Cast($id:Int!){ Media(id:$id,type:ANIME,isAdult:false){ characters(sort:[ROLE,RELEVANCE],perPage:12){ nodes {name{full} image{medium}} } } }",
            "variables":{"id":id},
        }));
        let cast = response.as_ref().map(people).unwrap_or_default();
        if tx
            .send(Update::Names(cast.iter().map(|(n, _)| n.clone()).collect()))
            .is_err()
        {
            return;
        }
        for (index, (_, url)) in cast.into_iter().enumerate() {
            if let Some(bytes) = http::image(&dir, &url).and_then(|name| portrait(&dir.join(name)))
            {
                if tx.send(Update::Photo(index + 1, bytes)).is_err() {
                    break;
                }
            }
        }
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_survive_missing_images_and_invalid_rows() {
        let nodes = json!([null, {"name":{"full":" Nori "}}, {"name":{"full":" "}}]);
        assert_eq!(
            people(&json!({"data":{"Media":{"characters":{"nodes":nodes}}}})),
            vec![("Nori".into(), String::new())]
        );
        assert!(http::image_url(
            "https://s4.anilist.co/file/anilistcdn/character/medium/1.jpg"
        ));
        assert!(!http::image_url(
            "https://example.org/file/anilistcdn/character/medium/1.jpg"
        ));
    }
    #[test]
    #[ignore = "contacts AniList and its CDN to check the character panel"]
    fn live_character_panel() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let updates = load(16498, dir.clone());
        let mut names = 0;
        let mut portraits = 0;
        for update in updates {
            match update {
                Update::Names(people) => names = people.len(),
                Update::Photo(i, data) => {
                    assert!((1..=names).contains(&i));
                    assert_eq!(data.len(), 28 * 38 * 4);
                    portraits += 1;
                }
            }
        }
        if dir.exists() {
            std::fs::remove_dir_all(dir).unwrap();
        }
        assert!(
            names > 0 && portraits > 0,
            "names={names} portraits={portraits}"
        );
    }

    #[test]
    fn portrait_is_small_premultiplied_bgra() {
        let file = std::env::temp_dir().join(format!("{}.png", uuid::Uuid::new_v4()));
        image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 128]))
            .save(&file)
            .unwrap();
        let data = portrait(&file).unwrap();
        std::fs::remove_file(file).unwrap();
        assert_eq!(data.len(), 28 * 38 * 4);
        assert_eq!(&data[..4], &[0, 0, 128, 128]);
    }
}
