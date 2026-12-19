// Marker for mcp-lint: #[cfg(test)]
//! Wide characters (CJK, emoji) in every diagram kind and direction: boxes
//! stay whole and text keeps its place.

use super::fence::Kind;
use super::frames_check::assert_frames_whole;
use super::picture::Picture;

fn drawn(kind: Kind, text: &str) -> String {
    let p = Picture::draw(kind, text);
    assert_frames_whole(p.canvas());
    p.canvas().to_text()
}

#[test]
fn swim_lanes_with_wide_names_messages_and_notes() {
    let text = [
        "sequenceDiagram",
        "participant 用户",
        "participant 服务器 as 服务器🚀",
        "用户->>服务器: 你好世界",
        "Note over 用户,服务器: 注意事项",
        "服务器-->>用户: ✅ 完成",
        "Note right of 服务器: 好",
    ]
    .join("\n");
    let pic = drawn(Kind::Sequence, &text);
    for part in ["用户", "服务器🚀", "你好世界", "注意事项", "✅ 完成"] {
        assert!(pic.contains(part), "{part}:\n{pic}");
    }
}

#[test]
fn deps_with_wide_names_and_labels_top_to_bottom_and_left_to_right() {
    let text = "应用: 主模块 工具🔧\n\t链接\n主模块: 源码 ; 编译器";
    for lr in [false, true] {
        let pic = drawn(Kind::Deps { left_to_right: lr }, text);
        for part in ["应用", "主模块", "工具🔧", "链接", "编译器"] {
            assert!(pic.contains(part), "lr={lr} {part}:\n{pic}");
        }
    }
}

#[test]
fn flowcharts_with_wide_text_in_every_shape_and_a_loop() {
    let body = "A[开始] --> B{好吗？}\nB -->|是| C(完成🎉)\nB -->|否| D[[修理]]\nD --> B";
    for head in ["flowchart TD", "flowchart LR"] {
        let pic = drawn(Kind::Flow, &format!("{head}\n{body}"));
        for part in ["开始", "好吗？", "完成🎉", "修理", "是", "否"] {
            assert!(pic.contains(part), "{head} {part}:\n{pic}");
        }
    }
}

#[test]
fn a_long_wide_label_is_cut_on_a_character_boundary() {
    let pic = drawn(Kind::Deps { left_to_right: false }, "应用: 库 ; 一二三四五六七八九十");
    assert!(
        pic.contains("一二三四五…"),
        "12 cells: five wide characters and the mark:\n{pic}"
    );
}

#[test]
#[should_panic(expected = "side of box")]
fn the_frame_check_catches_a_box_broken_by_a_wide_character() {
    use super::canvas::Canvas;
    use super::cell::Role;
    let mut c = Canvas::new();
    c.frame((0, 0), (6, 3), ['┌', '┐', '└', '┘']);
    // Two wide characters in a box made for one: the second covers the right border.
    c.text(2, 1, "你好", Role::Text);
    assert_frames_whole(&c);
}
