/// アプリケーション名
pub const APP_NAME: &str = "DatePicker";

/// アプリケーションバージョン
const VERSION: &str = env!("CARGO_PKG_VERSION");

// ウィンドウのサイズ

/// ウィンドウの幅
const WINDOW_WIDTH: f32 = 340.0;
/// ウィンドウの高さ
const WINDOW_HEIGHT: f32 = 360.0;

/// ラベルの幅
const LABEL_WIDTH: f32 = 40.0;
/// セパレーターのスペース
const SEPARATOR_SPACING: f32 = 4.0;

// ボタンのフォントサイズ

/// ボタンのフォントサイズの最小値
const BUTTON_FONT_SIZE_MIN: f32 = 10.0;
/// ボタンのフォントサイズの最大値
const BUTTON_FONT_SIZE_MAX: f32 = 30.0;
/// ボタンのフォントサイズの範囲
const BUTTON_FONT_RANGE: std::range::legacy::RangeInclusive<f32> = BUTTON_FONT_SIZE_MIN..=BUTTON_FONT_SIZE_MAX;

// ボタンのサイズ

/// ボタンのサイズの最小値
const BUTTON_SIZE_MIN: f32 = 20.0;
/// ボタンのサイズの最大値
const BUTTON_SIZE_MAX: f32 = 240.0;
/// ボタンのサイズの範囲
const BUTTON_SIZE_RANGE: std::range::legacy::RangeInclusive<f32> = BUTTON_SIZE_MIN..=BUTTON_SIZE_MAX;

// ポップアップの位置

/// ポップアップの位置の最小値
const PUPUP_POSITION_MIN: f32 = 0.0;
/// ポップアップの位置の最大値
const PUPUP_POSITION_MAX: f32 = 150.0;
/// ポップアップの位置の範囲
const PUPUP_POSITION_RANGE: std::range::legacy::RangeInclusive<f32> = PUPUP_POSITION_MIN..=PUPUP_POSITION_MAX;

// 日付ピッカーの設定

/// 選択色
const SELECTED_COLOR: egui::Color32 = egui::Color32::from_rgb(166, 61, 92);
/// ボタンのサイズ
const BUTTON_SIZE: egui::Vec2 = egui::Vec2::new(150.0, 30.0);
/// ボタンのフォントサイズ
const BUTTON_FONT_SIZE: f32 = 20.0;
/// ポップアップの位置
const PUPUP_POSITION: egui::Pos2 = egui::Pos2::new(8.0, 40.0);

// メイン関数
/// メイン関数
/// * `return` - エラー
fn main() -> eframe::Result {
    env_logger::init();

    // ウィンドウオプションを作成
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("{} v{}", APP_NAME, VERSION))
            .with_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_min_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_max_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_maximize_button(false)
            .with_resizable(false),
        ..Default::default()
    };

    // ウィンドウを表示
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|_| Ok(Box::new(Render::new()))),
    )
}
/// ラベルを追加する
/// * `ui` - ユーザーインターフェース
/// * `label` - ラベル
/// * `return` - ラベルのレスポンス
fn label(
    ui: &mut egui::Ui,
    label: &str,
) -> egui::Response {
    ui.allocate_ui_with_layout(
        egui::vec2(LABEL_WIDTH, ui.spacing().interact_size.y),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            ui.set_min_width(LABEL_WIDTH);
            ui.label(label)
        }
    ).inner
}

/// セパレーターのスペース
/// * `ui` - ユーザーインターフェース
fn separator_spacing(ui: &mut egui::Ui) {
    ui.add_space(SEPARATOR_SPACING);
    ui.separator();
    ui.add_space(SEPARATOR_SPACING);
}

/// ラベル後の残り幅に合わせてスライダーのレール幅を決める
/// * `ui` - UI
/// * `return` - スライダーのレール幅
fn remaining_slider_width(ui: &egui::Ui) -> f32 {
    let spacing = ui.spacing();
    (ui.available_width() - spacing.item_spacing.x - spacing.interact_size.x).max(0.0)
}

/// sRGBを線形に変換する
/// * `color` - sRGBの色
/// * `return` - 線形の色
fn srgb_to_linear(color: egui::Color32) -> [f32; 3] {
    let r = (color[0] as f32 / 255.0).clamp(0.0, 1.0);
    let g = (color[1] as f32 / 255.0).clamp(0.0, 1.0);
    let b = (color[2] as f32 / 255.0).clamp(0.0, 1.0);

    [r, g, b]
}

/// 線形をsRGBに変換する
/// * `color` - 線形の色
/// * `return` - sRGBの色
fn linear_to_srgb(color: [f32; 3]) -> [f32; 3] {
    let r = (color[0] * 255.0).clamp(0.0, 255.0);
    let g = (color[1] * 255.0).clamp(0.0, 255.0);
    let b = (color[2] * 255.0).clamp(0.0, 255.0);

    [r, g, b]
}

/// テーマ
#[derive(PartialEq, Eq)]
enum Theme {
    Light,
    Dark,
}
impl Theme {
    pub fn to_str(&self) -> &str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

/// 言語
#[derive(PartialEq, Eq)]
enum Language {
    En,
    Ja,
}
impl Language {
    pub fn to_str(&self) -> &str {
        match self {
            Language::En => "en",
            Language::Ja => "ja",
        }
    }
    pub fn to_label(&self) -> &str {
        match self {
            Language::En => "English",
            Language::Ja => "Japanese",
        }
    }
}

/// アプリケーションの状態
struct AppState{
    theme: Theme,
    selected_color: [f32; 3],
    button_size: egui::Vec2,
    button_font_size: f32,
    pupup_position: egui::Pos2,
    language: Language,
}
impl AppState {
    pub fn new() -> Self {
        let selected_color = srgb_to_linear(SELECTED_COLOR);

        Self {
            theme: Theme::Dark,
            selected_color: selected_color,
            button_size: BUTTON_SIZE,
            button_font_size: BUTTON_FONT_SIZE,
            pupup_position: PUPUP_POSITION,
            language: Language::En,
        }
    }
}

/// ウィンドウ描画
struct Render {
    // DatePickerに渡す日付
    date: jiff::civil::Date,
    /// アプリケーションの状態
    app_state: AppState,
}
impl Render {
    /// 描画を初期化する
    /// * `return` - 描画
    pub fn new() -> Self {
        Self {
            date: jiff::Zoned::now().date(),
            app_state: AppState::new(),
        }
    }

    /// 選択色を取得する
    /// * `return` - 選択色
    fn selected_color(&self) -> egui::Color32 {
        let color = linear_to_srgb(self.app_state.selected_color);

        egui::Color32::from_rgb(color[0] as u8, color[1] as u8, color[2] as u8)
    }
}
impl eframe::App for Render {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            let selected_color = self.selected_color();

            //DatePicker を描画
            ui.add_sized(self.app_state.button_size,
                date_picker::DatePicker::new(&mut self.date)
                    .selected_color(selected_color)
                    .button_font_size(self.app_state.button_font_size)
                    .pupup_position(self.app_state.pupup_position)
                    .language(self.app_state.language.to_str())
            );

            ui.add_space(SEPARATOR_SPACING);

            // リセットボタン
            ui.horizontal(|ui| {
                ui.add_space(280.0);
                if ui.button("Reset").clicked() {
                    self.app_state = AppState::new();
                }
            });

            separator_spacing(ui);

            // 以下、設定用UI
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .show(ui, |ui|
            {
                // テーマ
                ui.label("Theme");
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.take_available_width();
                    ui.horizontal(|ui| {
                        if ui.radio_value(&mut self.app_state.theme, Theme::Dark, Theme::Dark.to_str()).changed() {
                            ui.ctx().set_visuals(egui::Visuals::dark());
                        }
                        if ui.radio_value(&mut self.app_state.theme, Theme::Light, Theme::Light.to_str()).changed() {
                            ui.ctx().set_visuals(egui::Visuals::light());
                        }
                    });
                });

                separator_spacing(ui);

                ui.label("Button Size");
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.take_available_width();

                    ui.horizontal(|ui| {
                        label(ui, "Width:");
                        ui.scope(|ui| {
                            ui.spacing_mut().slider_width = remaining_slider_width(ui);
                            ui.add(egui::Slider::new(&mut self.app_state.button_size.x, BUTTON_SIZE_RANGE));
                        });
                    });
                    ui.horizontal(|ui| {
                        label(ui, "Height:");
                        ui.scope(|ui| {
                            ui.spacing_mut().slider_width = remaining_slider_width(ui);
                            ui.add(egui::Slider::new(&mut self.app_state.button_size.y, BUTTON_SIZE_RANGE));
                        });
                    });
                });

                ui.add_space(SEPARATOR_SPACING);

                ui.label("Button Font Size");
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.take_available_width();
                    ui.horizontal(|ui| {
                        label(ui, "Size:");
                        ui.scope(|ui| {
                            ui.spacing_mut().slider_width = remaining_slider_width(ui);
                            ui.add(egui::Slider::new(&mut self.app_state.button_font_size, BUTTON_FONT_RANGE));
                        });
                    });
                });

                separator_spacing(ui);

                ui.label("Language");
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.take_available_width();
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("Language")
                            .selected_text(self.app_state.language.to_label())
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.app_state.language, Language::En, Language::En.to_label());
                                ui.selectable_value(&mut self.app_state.language, Language::Ja, Language::Ja.to_label());
                            });
                    });
                });

                ui.add_space(SEPARATOR_SPACING);

                ui.label("Selected Color");
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.take_available_width();
                    ui.color_edit_button_rgb(&mut self.app_state.selected_color);
                });

                ui.add_space(SEPARATOR_SPACING);

                ui.label("Pupup Position");
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.take_available_width();
                    ui.horizontal(|ui| {
                        label(ui, "X:");
                        ui.scope(|ui| {
                            ui.spacing_mut().slider_width = remaining_slider_width(ui);
                            ui.add(egui::Slider::new(&mut self.app_state.pupup_position.x, PUPUP_POSITION_RANGE));
                        });
                    });
                    ui.horizontal(|ui| {
                        label(ui, "Y:");
                        ui.scope(|ui| {
                            ui.spacing_mut().slider_width = remaining_slider_width(ui);
                            ui.add(egui::Slider::new(&mut self.app_state.pupup_position.y, PUPUP_POSITION_RANGE));
                        });
                    });
                });
            });
        });
    }
}
