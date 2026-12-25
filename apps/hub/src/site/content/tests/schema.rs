//! The content model's check and the site's content files, without a store: each problem named at
//! its field, a file that does not check out stopping the site with its path, the built-in site's
//! items, and a white-label site serving only its own.

use super::{HOW_TO, POST, site_dir};
use crate::site::content::schema::model::{Files, Item, Kind, Status, VideoSource};
use crate::site::content::schema::service::problems;
use crate::site::content::seed::model::parse;

fn files() -> Files {
    Files {
        pictures: vec!["preview.png".into()],
        videos: vec!["tour.mp4".into()],
    }
}

fn how_to() -> Item {
    parse("content/guides/connect-an-ai.md", HOW_TO)
        .unwrap()
        .item
}

fn fields(item: &Item) -> Vec<String> {
    problems(item, &files())
        .into_iter()
        .map(|p| p.field)
        .collect()
}

#[test]
fn a_well_formed_item_of_each_kind_has_no_problem() {
    assert!(
        fields(&how_to()).is_empty(),
        "{:?}",
        problems(&how_to(), &files())
    );
    let post = parse("content/blog/hello.md", POST).unwrap();
    assert_eq!(post.item.kind, Kind::Post);
    assert_eq!(post.status, Status::Published);
    assert!(fields(&post.item).is_empty());
}

#[test]
fn each_problem_is_named_at_its_field_with_what_to_do() {
    let mut item = how_to();
    item.slug = "Not A Slug".into();
    item.title = " ".into();
    item.tags = vec!["ok".into(), "Bad Tag".into(), "ok".into()];
    item.share_image = Some("missing.png".into());
    item.release = Some("1.0".into());
    item.steps[0].start = Some(30);
    item.steps[0].end = Some(10);
    item.steps[1].image = Some("nope.png".into());
    item.steps[2].end = Some(200);
    let found = problems(&item, &files());
    let at: Vec<&str> = found.iter().map(|p| p.field.as_str()).collect();
    for field in [
        "slug",
        "title",
        "tags.2",
        "tags.3",
        "share_image",
        "release",
        "steps.1.end",
        "steps.2.image",
        "steps.3.end",
    ] {
        assert!(at.contains(&field), "{field} not in {at:?}");
    }
    let picture = found.iter().find(|p| p.field == "share_image").unwrap();
    assert!(
        picture.message.contains("preview.png"),
        "names the pictures it may be: {}",
        picture.message
    );
    let release = found.iter().find(|p| p.field == "release").unwrap();
    assert!(
        release.message.contains("how_to has no release"),
        "{}",
        release.message
    );
}

#[test]
fn a_how_to_needs_its_steps_and_a_part_of_the_video_needs_the_video() {
    let mut item = how_to();
    item.video = None;
    assert!(fields(&item).contains(&"steps.1.start".to_string()));
    item.steps.clear();
    assert!(fields(&item).contains(&"steps".to_string()));
}

#[test]
fn a_video_is_a_youtube_id_or_a_file_of_the_site_s_one_of_the_two() {
    let mut item = parse("content/videos/tour.md", super::VIDEO).unwrap().item;
    assert!(fields(&item).is_empty());
    for (youtube, file, ok) in [
        (Some("aqz-KE-bpKQ"), None, true),
        (Some("https://youtu.be/aqz-KE-bpKQ"), None, false),
        (None, Some("tour.mp4"), true),
        (None, Some("other.mp4"), false),
        (Some("aqz-KE-bpKQ"), Some("tour.mp4"), false),
        (None, None, false),
    ] {
        item.video = Some(VideoSource {
            youtube: youtube.map(str::to_string),
            file: file.map(str::to_string),
            seconds: Some(10),
            rendered: false,
        });
        assert_eq!(
            fields(&item).is_empty(),
            ok,
            "{youtube:?} {file:?}: {:?}",
            problems(&item, &files())
        );
    }
    item.video = None;
    assert_eq!(fields(&item), ["video"], "a video needs one");
}

#[test]
fn a_content_file_that_does_not_check_out_names_its_path_and_what_to_fix() {
    let cases = [
        ("content/blog/Bad Name.md", POST, "not a slug"),
        ("content/blog/x.md", "title = 1", "front matter"),
        (
            "content/blog/x.md",
            "+++\ntitle = \"t\"\n",
            "no closing +++",
        ),
        (
            "content/blog/x.md",
            "+++\ntitle = \"t\"\ndescription = \"d\"\nauthor = \"a\"\nstatus = \"published\"\n+++\n",
            "needs published",
        ),
        (
            "content/blog/x.md",
            "+++\nkind = \"guide\"\ntitle = \"t\"\ndescription = \"d\"\nauthor = \"a\"\nstatus = \"draft\"\n+++\n",
            "lives in content/guides/",
        ),
        (
            "content/blog/x.md",
            "+++\ntitle = \"t\"\ndescription = \"d\"\nauthor = \"a\"\nstatus = \"draft\"\ncolour = \"red\"\n+++\n",
            "colour",
        ),
    ];
    for (path, text, says) in cases {
        let error = parse(path, text).unwrap_err();
        assert!(error.starts_with(path), "{error}");
        assert!(error.contains(says), "{path}: {error} does not say {says}");
    }
}

#[test]
fn the_built_in_site_ships_its_items_and_its_changelog_entry_waits_as_a_draft() {
    let site = crate::site::builtin();
    let slugs: Vec<(&str, Status)> = site
        .content
        .iter()
        .map(|seed| (seed.item.slug.as_str(), seed.status))
        .collect();
    assert_eq!(
        slugs,
        [
            ("welcome", Status::Published),
            ("v0-1-0", Status::Draft),
            ("connect-claude", Status::Published),
            ("add-a-machine", Status::Published),
        ]
    );
    // White-label: the product's name comes from the site, never from an item's own words.
    for seed in &site.content {
        assert!(seed.item.title.contains("{product}") || !seed.item.title.contains(site.name()));
    }
}

#[test]
fn a_site_directory_serves_only_its_own_items_and_refuses_a_bad_one() {
    let dir = tempfile::tempdir().unwrap();
    let site = site_dir(dir.path(), &[("content/blog/hello.md", POST)]);
    let loaded = crate::site::Site::load(&site).unwrap();
    let slugs: Vec<&str> = loaded
        .content
        .iter()
        .map(|seed| seed.item.slug.as_str())
        .collect();
    assert_eq!(
        slugs,
        ["hello"],
        "none of the built-in site's items carry over"
    );

    std::fs::write(
        site.join("content/blog/hello.md"),
        POST.replace("preview.png", "missing.png"),
    )
    .unwrap();
    let error = crate::site::Site::load(&site).unwrap_err();
    assert!(
        error.contains("content/blog/hello.md: share_image"),
        "{error}"
    );

    std::fs::write(site.join("content/blog/hello.md"), POST).unwrap();
    std::fs::create_dir_all(site.join("content/drafts")).unwrap();
    let error = crate::site::Site::load(&site).unwrap_err();
    assert!(error.contains("content/drafts"), "{error}");
    std::fs::remove_dir(site.join("content/drafts")).unwrap();
    std::fs::write(site.join("content/blog/notes.txt"), "x").unwrap();
    let error = crate::site::Site::load(&site).unwrap_err();
    assert!(error.contains("content/blog/notes.txt"), "{error}");
}

#[test]
fn a_body_that_does_not_draw_stops_the_site_with_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let broken = format!("{POST}\n```\nnever closed\n");
    let site = site_dir(
        dir.path(),
        &[
            ("content/blog/hello.md", &broken),
            (
                "content/blog/pic.md",
                &POST.replace("## Why", "![A picture](absent.png)"),
            ),
        ],
    );
    let error = crate::site::Site::load(&site).unwrap_err();
    assert!(
        error.contains("content/blog/hello.md: body: a ``` code block is not closed"),
        "{error}"
    );
    assert!(
        error.contains("content/blog/pic.md: body: ![A picture](absent.png)"),
        "{error}"
    );
}
