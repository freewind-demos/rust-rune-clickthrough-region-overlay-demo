# rust-rune-clickthrough-region-overlay-demo

## 简介

一块铺满屏幕的透明浮层，压在别的 App 上面。浮层里只有一个蓝色边框的矩形框和框底部一条控制栏：

- 框里是**全穿透**的：鼠标点击、滚轮、键盘打字全部落到框下面的 App（终端、编辑器）上，就像浮层不存在。
- 控制栏是浮层里**唯一的**原生输入区域：只有这块小矩形吃鼠标，两个 `−` / `＋` 按钮能点中，点一下框就变窄或变宽一格，肉眼立刻能确认点击确实被浮层吃到了。

技术点只有一个：Rune 的 `OverlayInput::Regions` —— 浮层默认整块全有或整块全无地吃鼠标，只有挂了 `.hit()` 的元素才从「穿透」里挖出可交互的小矩形。这个 demo 把「挖哪一块」和「怎么验证」讲清楚。

## 快速开始

### 环境要求

- Rust 1.85+（本项目是 edition 2024，Rune 的依赖也要 2024 edition）
- macOS 14+（本 demo 只在 macOS 上验证过。Windows / Linux 用的是同一套 API；Wayland 上没有 layer-shell 时浮层退化成普通 toplevel，`Regions` 会变成整块吃鼠标）
- 首次 `cargo build` 要从 GitHub 拉 Rune 全量依赖，大约一分钟以上

### 运行

```bash
cargo run
```

屏幕上会出现一个带蓝色边框的矩形框和底部的控制栏。先把一个终端窗口拖到框的位置：

- 在框里点一下 → 终端拿到焦点；继续打字、滚动、拖选，全部打给终端。
- 点控制栏的 `＋` / `−` → 框变宽变窄；点框里的空白处则不会有任何反应。

不需要真的挂到桌面上验证也可以出图（真实 GPU 渲染，不弹窗）：

```bash
cargo run -- --snap /tmp/overlay.png --scale 2 --size 960x640
```

`cargo test` 有两条断言：浮层里恰好只有一个 hit 区域且框心不在其中；点 `＋` 按钮后框宽加一格。

## 注意事项

**`OverlayInput` 默认不是 Regions。** 默认是 `Legacy`，会按 `OverlaySpec::interactive` 退化成 `All`（整块吃鼠标）或 `None`（整块穿透）。只写 `.hit()` 却不把 `OverlayOptions::input` 设成 `Regions`，行为完全不是你要的。

**`.hit()` 只标「原生输入区域」，不加回调。** Rune 的源码注释写得很直白：*Mark the drawn, ancestor-clipped rectangle as native overlay input. Does not add a handler.* 想响应点击还得自己挂 `.on_press`。反过来，`.on_press` 也不会替你扩大原生区域。

**区域是矩形并集，不认圆角和描边。** 所以千万别给那个大框挂 `.hit()`：一旦挂上，框内整块矩形都会拦鼠标，穿透就没了，而且因为框里本来不画东西，你从画面上完全看不出来，只会觉得「点了没反应」。

**别拿光标当判据。** 控制栏上写了 `.cursor(Cursor::Pointer)`，但 Rune 的文档说明过：macOS 上一个非 key 的浮层只有在它所属的 App 处于前台时才会换光标（要在后台也换，得开 `macos-background-cursor` feature，那条路用的是私有 API）。浮层通常永远不是前台 App，所以看不到手型是正常的，判断穿透是否生效要靠 `hit_regions` 断言或真的点一下。

**macOS 上没有真正的「形状窗口」。** Rune 的做法是：浮层自己以 120Hz 采样指针位置，越过某个 hit 矩形边界时翻转 `NSPanel.ignoresMouseEvents`（见 `crates/rune/src/platform/macos/pointer.rs` 里的 `observe`）。所以边界切换最多滞后约一帧（8ms）：非常快地掠过边界时，可能有一次点击落到了浮层这一侧。这是实现代价，不是用错 API。

**控制栏的按钮不需要各自 `.hit()`。** 控制栏整体是一个 hit 区域，按钮在它内部，事件进来后照常走正常的命中测试派发。给每个按钮也加 `.hit()` 只是把同样的矩形并集算了两遍。

**键盘不能抢。** `OverlayOptions::keys` 默认 `KeyPolicy::None`，浮层永远不成为 key 窗口，所以压在编辑器上也能直接打字。改成 `OnDemand` 后，点一下控制栏浮层就会拿走键盘焦点，框下面那个 App 就收不到字了。

**无头 `--snap` 不画原生浮层。** `App::overlay` 的文档明确写 *Headless runs don't draw overlays*，所以本项目保留了一个运行时隐藏的主窗口，它渲染同一份图层（只多铺一层底色），`--snap` 出的是它。图和实机是同一个 `layer()` 函数，不会有第二份布局。

**不要用普通窗口做这件事。** `WindowOptions::click_through` 只有全有和全无两档；想要「一块穿透、一小块可点」，只能走 overlay 的 `Regions`。

## 教程

### 1. 建一个 FullScreen 浮层，输入模式设成 Regions

```rust
let mut app = rune::App::new(AppSpec::new("Click-through overlay", (960.0, 640.0), || (), preview_view))
    .window_options(WindowOptions { visible: false, ..Default::default() });
let overlay = app.overlay(
    OverlaySpec::new("click-through-overlay", (960.0, 640.0), overlay_view).options(OverlayOptions {
        placement: Some(OverlayPlacement::FullScreen),
        input: OverlayInput::Regions,
        ..Default::default()
    }),
    State::default(),
);
overlay.show();
app.run();
```

`App::overlay` 挂的是原生面板（macOS 上是 `NSPanel`），不是窗口；它有自己的状态类型，和主窗口的状态互不相干。`placement: FullScreen` 让面板铺满整块屏幕，尺寸由系统按显示器给，所以 view 的根节点直接用 `w_full().h_full()`。

### 2. 框只画边框，控制栏贴在框的底边上

```rust
let frame = el().key("frame").size(s.width, 340.0).radius(radius::LG).border(2.0, accent);
//    ↑ 没有 fill，也没有 .hit()
let bar = row().key("bar").h(44.0).padding(space::S2).gap(space::S2)
    .fill(t.card).border(1.0, t.card_border)
    .pin(Some(space::S1), None, Some(space::S1), Some(space::S1))  // 左、右、下贴边
    .hit();
let frame = frame.child(bar);
col().w_full().h_full().center().child(frame)
```

`pin(left, top, right, bottom)` 是绝对定位：左右下三边同时给值，宽度就由父元素算出来，不要再写 `w_full()` —— 两者同时存在时宽度按父级的边框盒算，控制栏会撑出框右边几个点。根节点也不能 `fill`：浮层得透明，桌面才透得出来。

### 3. 为什么 `Regions` 能做到「部分穿透」

投递链分两段，两段都要对：

1. **原生的门**：这块 `NSPanel` 到底接不接这次点击。`OverlayInput::Regions` 下，Rune 每 8ms 采样一次指针，只要落在任意一个 `.hit()` 矩形里，就把 `ignoresMouseEvents` 设成 `false`，否则设回 `true`。落在 `true` 的窗口上，AppKit 直接把点击交给下面的窗口，浮层连事件都收不到。
2. **运行时的命中测试**：事件进来之后，Rune 在自己的元素树里找命中的 handler。挂在控制栏上的 `.on_press` 就在这一步被调用。

所以「框内穿透 + 控制栏可点」= 只给控制栏加 `.hit()`，框一个都不加。`cargo test` 里的第一条断言就是把第 1 段钉死：

```rust
let regions = rt.hit_regions().to_vec();
assert_eq!(regions.len(), 1);                       // 只有控制栏一个区域
let (bar_x, bar_y) = rt.find("bar").unwrap();
assert!(inside(&regions, bar_x, bar_y));            // 控制栏在里面
let (frame_x, frame_y) = rt.find("frame").unwrap();
assert!(!inside(&regions, frame_x, frame_y));       // 框心必须在外面
```

`Runtime::hit_regions()` 返回的就是交给原生那一侧的矩形列表，用它断言比截图可靠：截图上少画一笔你也看不出来，矩形列表里多一个就是真漏了穿透。

### 4. 验证与出图

```bash
cargo build -j 4          # 编译
cargo test -j 4           # 两条断言：区域只有控制栏、按钮回调生效
cargo run -j 4 -- --snap /tmp/overlay.png --scale 2 --size 960x640
```

`--snap` 是真实 GPU 渲染到离屏再读回 PNG：`scale 2` 出 2 倍图（1920×1280），确认不是全白全黑、边框和控制栏都在。因为无头不画原生浮层，这张图来自那个隐藏的主窗口，渲染的是同一个 `layer()`。
