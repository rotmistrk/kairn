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
fn er_and_class_diagrams_with_wide_names_fields_and_cardinalities() {
    let er = "erDiagram\n客户 ||--o{ 订单 : 下单\n客户 {\nstring 名字 PK\n}";
    let pic = drawn(Kind::Er, er);
    for part in ["客户", "订单", "0..* 下单", "string 名字 PK"] {
        assert!(pic.contains(part), "{part}:\n{pic}");
    }
    for (dir, inherit) in [("", "△"), ("direction LR\n", "◁")] {
        let body = "动物 <|-- 鸭子\n动物 : +年龄 int\n动物 \"1\" *-- \"4\" 腿 : 有";
        let class = format!("classDiagram\n{dir}{body}");
        let pic = drawn(Kind::Class, &class);
        for part in ["动物", "鸭子", "+年龄 int", "4 有", "◆", inherit] {
            assert!(pic.contains(part), "{dir:?} {part}:\n{pic}");
        }
    }
}

#[test]
fn subgraph_frames_with_wide_titles_and_members() {
    for head in ["flowchart TD", "flowchart LR"] {
        let body = "subgraph 后端 [后端服务🚀]\nA[接口] --> B[(数据库)]\nend\nC[客户] --> A";
        let text = format!("{head}\n{body}");
        let pic = drawn(Kind::Flow, &text);
        for part in ["后端服务🚀", "接口", "数据库", "客户"] {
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
