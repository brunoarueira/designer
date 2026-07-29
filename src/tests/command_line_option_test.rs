use std::fs::{read_to_string, remove_file};

use super::test_helpers::fixture_path;

use crate::build_cli;
use crate::cli::command_line_option::CommandLineOption;
use crate::decoder::Image;

#[test]
fn test_color_palette_output_as_rgb_to_stdout() {
    let mut result = Vec::new();
    let path = fixture_path("image-fixture-rgba.png");
    let image = Image::new(&path);
    let matches = build_cli().get_matches_from(vec!["designer", "-b", &path, "-f", "rgb", "-p"]);
    let command_line_option = CommandLineOption::new(&matches, &image);

    command_line_option.handle(&mut result);

    assert_eq!(
        result,
        b"rgb(116,116,116)\nrgb(4,4,4)\nrgb(252,228,132)\nrgb(152,172,68)\nrgb(60,172,128)\nrgb(120,172,60)\nrgb(120,172,60)\nrgb(120,172,60)\nrgb(120,172,60)\n"
    );
}

#[test]
fn test_color_palette_output_as_hex_to_stdout() {
    let mut result = Vec::new();
    let path = fixture_path("image-fixture-rgba.png");
    let image = Image::new(&path);
    let matches = build_cli().get_matches_from(vec!["designer", "-b", &path, "-f", "hex", "-p"]);
    let command_line_option = CommandLineOption::new(&matches, &image);

    command_line_option.handle(&mut result);

    assert_eq!(
        result,
        b"#747474\n#040404\n#FCE484\n#98AC44\n#3CAC80\n#78AC3C\n#78AC3C\n#78AC3C\n#78AC3C\n"
    );
}

#[test]
fn test_dominant_color_as_rgb_to_stdout() {
    let mut result = Vec::new();
    let path = fixture_path("image-fixture-rgba.png");
    let image = Image::new(&path);
    let matches = build_cli().get_matches_from(vec!["designer", "-b", &path, "-f", "rgb", "-d"]);
    let command_line_option = CommandLineOption::new(&matches, &image);

    command_line_option.handle(&mut result);

    assert_eq!(result, b"rgb(116,116,116)\n");
}

#[test]
fn test_dominant_color_as_hex_to_stdout() {
    let mut result = Vec::new();
    let path = fixture_path("image-fixture-rgba.png");
    let image = Image::new(&path);
    let matches = build_cli().get_matches_from(vec!["designer", "-b", &path, "-f", "hex", "-d"]);
    let command_line_option = CommandLineOption::new(&matches, &image);

    command_line_option.handle(&mut result);

    assert_eq!(result, b"#747474\n");
}

#[test]
fn test_color_palette_output_as_rgb_to_file() {
    let mut result = Vec::new();
    let path = fixture_path("image-fixture-rgba.png");
    let image = Image::new(&path);
    let matches = build_cli().get_matches_from(vec![
        "designer", "-b", &path, "-f", "rgb", "-p", "-o", "file",
    ]);
    let command_line_option = CommandLineOption::new(&matches, &image);

    command_line_option.handle(&mut result);

    let output_filename = format!("{}.txt", image.file_basename());
    let content = read_to_string(&output_filename).unwrap();
    remove_file(&output_filename).unwrap();

    assert_eq!(
        content,
        "rgb(116,116,116),rgb(4,4,4),rgb(252,228,132),rgb(152,172,68),rgb(60,172,128),rgb(120,172,60),rgb(120,172,60),rgb(120,172,60),rgb(120,172,60)"
    );
    assert_eq!(
        result,
        format!("File {} was successfully created!\n", output_filename).into_bytes()
    );
}

#[test]
fn test_color_palette_output_as_hex_to_file() {
    let mut result = Vec::new();
    let path = fixture_path("image-fixture-rgb.png");
    let image = Image::new(&path);
    let matches = build_cli().get_matches_from(vec![
        "designer", "-b", &path, "-f", "hex", "-p", "-o", "file",
    ]);
    let command_line_option = CommandLineOption::new(&matches, &image);

    command_line_option.handle(&mut result);

    let output_filename = format!("{}.txt", image.file_basename());
    let content = read_to_string(&output_filename).unwrap();
    remove_file(&output_filename).unwrap();

    assert_eq!(
        content,
        "#444444,#6C6C6C,#7C7C7C,#040404,#9C9C9C,#D4D4D4,#F7F5DD,#DCDCDC,#FCEC84"
    );
    assert_eq!(
        result,
        format!("File {} was successfully created!\n", output_filename).into_bytes()
    );
}

#[test]
fn test_color_palette_output_from_not_found_image_to_file() {
    let mut result = Vec::new();
    let path = fixture_path("image-fixture2.png");
    let image = Image::new(&path);
    let matches = build_cli().get_matches_from(vec![
        "designer", "-b", &path, "-f", "rgb", "-p", "-o", "file",
    ]);
    let command_line_option = CommandLineOption::new(&matches, &image);

    command_line_option.handle(&mut result);

    assert_eq!(result, b"The palette could not be extracted from image\n");
}

#[test]
fn test_palette_size_output_using_default_size() {
    let mut result = Vec::new();
    let path = fixture_path("image-fixture-rgba.png");
    let image = Image::new(&path);
    let matches = build_cli().get_matches_from(vec!["designer", "-b", &path, "-f", "rgb", "-p"]);
    let command_line_option = CommandLineOption::new(&matches, &image);

    command_line_option.handle(&mut result);

    assert_eq!(
        result,
        b"rgb(116,116,116)\nrgb(4,4,4)\nrgb(252,228,132)\nrgb(152,172,68)\nrgb(60,172,128)\nrgb(120,172,60)\nrgb(120,172,60)\nrgb(120,172,60)\nrgb(120,172,60)\n"
    );
}

#[test]
fn test_palette_size_output_using_custom_size() {
    let mut result = Vec::new();
    let path = fixture_path("image-fixture-rgba.png");
    let image = Image::new(&path);
    let matches = build_cli().get_matches_from(vec![
        "designer", "-b", &path, "-f", "rgb", "-p", "-s", "2",
    ]);
    let command_line_option = CommandLineOption::new(&matches, &image);

    command_line_option.handle(&mut result);

    assert_eq!(
        result,
        b"rgb(116,116,116)\nrgb(4,4,4)\nrgb(252,228,132)\n"
    );
}
