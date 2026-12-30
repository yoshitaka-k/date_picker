pub(crate) mod font;
pub(crate) mod lang;
pub(crate) mod svg;

pub(crate) fn install(ctx: &egui::Context) {
    font::install(ctx);
    svg::install(ctx);
}
