//! 全屏穿透浮层：框里的一切鼠标动作都落到浮层下面的 App，只有框底部那条控制栏拦鼠标。

#![forbid(unsafe_code)]

use rune::tok::{self, radius, space, type_};
use rune::{
    AppSpec, Color, Cursor, Cx, El, OverlayInput, OverlayOptions, OverlayPlacement, OverlaySpec,
    WindowOptions, col, el, row, text,
};

/// 框宽的上下限与步长（点）。控制栏的 −/＋ 每按一次改一格。
const MIN_WIDTH: f32 = 280.0;
const MAX_WIDTH: f32 = 880.0;
const STEP: f32 = 40.0;

/// 浮层自己的状态。只有框宽一个字段：它一变，框就跟着变宽变窄，
/// 用户肉眼就能确认「这次点击确实被控制栏吃到了」。
struct State {
    width: f32,
}

impl Default for State {
    fn default() -> Self {
        Self { width: 560.0 }
    }
}

/// 一个控制栏按钮。`.hit()` 不挂在这里：控制栏整体已经是一个 hit 区域，
/// 按钮只需要回调就能在原生命中的区域内部拿到点击。
fn button(key: &'static str, label: &'static str) -> El {
    let t = tok::theme(true);
    el()
        .key(key)
        .role("button")
        .size(32.0, 26.0)
        .radius(radius::SM)
        .fill(t.card)
        .border(1.0, t.card_border)
        .hover(t.hover)
        .press(t.press)
        // 区域内的手型光标。macOS 上非 key 浮层要等它所属的 App 在前台才真的生效，
        // 所以它只是镞上添花，判断穿透是否生效要看 hit 区域。
        .cursor(Cursor::Pointer)
        .center()
        .child(text(label).font(type_::LABEL).color(t.text))
}

/// 框 + 控制栏。浮层视图和无头出图的主窗口视图共用这一份，图和实机是同一个东西。
fn layer(s: &State) -> El {
    let t = tok::theme(true);
    let accent = Color {
        r: 0.34,
        g: 0.78,
        b: 1.0,
        a: 1.0,
    };
    // 控制栏：贴在框的底边内侧，是全屏浮层里唯一的 hit 区域。
    // 靠 `.hit()` 把这一块矩形标成原生输入区域；不标，它就只是一块画出来的像素。
    let bar = row()
        .key("bar")
        .h(44.0)
        .padding(space::S2)
        .gap(space::S2)
        .radius(radius::SM)
        .fill(t.card)
        .border(1.0, t.card_border)
        // 绝对定位到父元素（框）的底边：left = S1、right = S1、bottom = S1，高度由 h(44) 定。
        .pin(Some(space::S1), None, Some(space::S1), Some(space::S1))
        .hit()
        .child(button("narrow", "−").on_press(|s: &mut State| {
            s.width = (s.width - STEP).max(MIN_WIDTH);
        }))
        .child(button("wide", "＋").on_press(|s: &mut State| {
            s.width = (s.width + STEP).min(MAX_WIDTH);
        }));
    // 矩形框：只有边框、不 fill、**不调用 `.hit()`**。不挂 hit 的元素既不是原生输入区域，
    // 也不是命中目标，框里的点击、滚动、打字会原样落到浮层下面的 App。
    let frame = el()
        .key("frame")
        .size(s.width, 340.0)
        .radius(radius::LG)
        .border(2.0, accent)
        .child(bar);
    col().w_full().h_full().center().child(frame)
}

/// 浮层视图：根节点不能 fill，整块浮层得是透明的，桌面才透得出来。
fn overlay_view(s: &State, _: &mut Cx<State>) -> El {
    layer(s)
}

/// 主窗口视图，只在无头出图（`--snap`）时用得上：无头运行不绘制原生浮层，
/// 所以让运行时隐藏的主窗口画同一份图层，只多铺一层底色，好在 PNG 里看清框和控制栏。
fn preview_view(_: &(), _: &mut Cx<()>) -> El {
    col()
        .w_full()
        .h_full()
        .fill(Color {
            r: 0.07,
            g: 0.08,
            b: 0.09,
            a: 1.0,
        })
        .center()
        .child(layer(&State::default()))
}

fn main() {
    // 主窗口只当无头出图的画布：运行时它不显示，桌面上只有浮层一块。
    let mut app = rune::App::new(AppSpec::new(
        "Click-through overlay",
        (960.0, 640.0),
        || (),
        preview_view,
    ))
    .window_options(WindowOptions {
        visible: false,
        ..Default::default()
    });
    let overlay = app.overlay(
        OverlaySpec::new("click-through-overlay", (960.0, 640.0), overlay_view).options(
            OverlayOptions {
                // 铺满整块屏幕，位置和尺寸由系统给，view 的根节点 w_full/h_full 就吃满了。
                placement: Some(OverlayPlacement::FullScreen),
                // 关键一行：只有挂了 `.hit()` 的元素拦鼠标，其余全部穿透。
                input: OverlayInput::Regions,
                // keys 保持默认的 KeyPolicy::None：浮层永远不抢键盘焦点，
                // 所以压在编辑器上时，框里打字仍打给编辑器。
                ..Default::default()
            },
        ),
        State::default(),
    );
    overlay.show();
    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    /// 这个 demo 唯一的技术约束：浮层里只有控制栏一个原生输入区域，框内一个都没有。
    #[test]
    fn only_the_control_bar_is_a_hit_region() {
        let mut rt = Runtime::new(
            State::default(),
            overlay_view,
            (960.0, 640.0),
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let regions = rt.hit_regions().to_vec();
        assert_eq!(regions.len(), 1, "只该有一个 hit 区域：{regions:?}");
        let (bar_x, bar_y) = rt.find("bar").expect("控制栏进了布局");
        assert!(inside(&regions, bar_x, bar_y), "控制栏中心落在区域外");
        let (frame_x, frame_y) = rt.find("frame").expect("框进了布局");
        assert!(!inside(&regions, frame_x, frame_y), "框心必须是穿透区");
    }

    /// 控制栏里的按钮回调是通的：点一下 ＋，框就加宽一格。
    #[test]
    fn pressing_the_bar_button_grows_the_frame() {
        let mut rt = Runtime::new(
            State::default(),
            overlay_view,
            (960.0, 640.0),
            Env::new(true, 2.0),
        );
        rt.frame(0.0);
        let (x, y) = rt.find("wide").expect("按钮进了布局");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.1);
        assert_eq!(rt.state.width, 560.0 + STEP);
    }

    fn inside(regions: &[[f32; 4]], x: f32, y: f32) -> bool {
        regions
            .iter()
            .any(|r| x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3])
    }
}
