#![allow(dead_code)]
extern crate alloc as alloc_crate;
extern crate alloc;

pub mod rt {
    pub fn run_ctors_once() {}
    pub fn maybe_link_cabi_realloc() {}
}

#[no_mangle]
pub unsafe extern "C" fn cabi_realloc(
    old_ptr: *mut u8,
    old_size: usize,
    align: usize,
    new_size: usize,
) -> *mut u8 {
    if new_size == 0 {
        return align as *mut u8;
    }
    let layout = if old_size == 0 {
        std::alloc::Layout::from_size_align_unchecked(new_size, align)
    } else {
        let old_layout = std::alloc::Layout::from_size_align_unchecked(old_size, align);
        return std::alloc::realloc(old_ptr, old_layout, new_size);
    };
    std::alloc::alloc(layout)
}

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.rs"));

use exports::craft::plugin::entry::Guest;
use craft::plugin::types::PluginError;
use craft::plugin::commands;
use serde::Deserialize;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

struct SkadisPlugin;

#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
enum FaceParam {
    Point([f64; 3]),
    FaceObj {
        #[serde(default)]
        point: Option<[f64; 3]>,
        #[serde(default)]
        face: Option<[f64; 3]>,
        #[serde(default)]
        body: Option<String>,
        #[serde(default)]
        index: Option<u64>,
        #[serde(default)]
        surface: Option<SurfaceInfo>,
    },
    Array(Vec<FaceParam>),
}

#[derive(Deserialize, Debug, Clone)]
struct SurfaceInfo {
    #[serde(rename = "type", default)]
    _kind: Option<String>,
    #[serde(default)]
    normal: Option<[f64; 3]>,
    #[serde(default)]
    _point: Option<[f64; 3]>,
}

#[derive(Deserialize, Debug)]
struct SelectionGetReply {
    #[serde(default)]
    items: Vec<SelectionItem>,
}

#[derive(Deserialize, Debug)]
struct SelectionItem {
    #[serde(rename = "type", default)]
    kind: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    index: Option<u64>,
    #[serde(default)]
    point: Option<[f64; 3]>,
    #[serde(default)]
    surface: Option<SurfaceInfo>,
}

#[derive(Deserialize, Debug)]
struct SketchInspectReply {
    #[serde(default)]
    points: Vec<SketchInspectPoint>,
    #[serde(default)]
    world_plane: Option<SketchWorldPlane>,
}

#[derive(Deserialize, Debug, Clone)]
struct SketchWorldPlane {
    #[serde(default)]
    origin: [f64; 3],
    #[serde(default)]
    x_dir: [f64; 3],
    #[serde(default)]
    y_dir: [f64; 3],
}

#[derive(Deserialize, Debug)]
struct SketchInspectPoint {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    at: Option<[f64; 2]>,
}

#[derive(Deserialize, Debug)]
struct FeatureResult {
    feature: u64,
}

#[derive(Deserialize, Debug)]
struct DocInspect {
    #[serde(default)]
    timeline: Vec<TimelineInspectItem>,
    #[serde(default)]
    params: Vec<ParamInspectItem>,
}

#[derive(Deserialize, Debug)]
struct ParamInspectItem {
    name: String,
}

#[derive(Deserialize, Debug)]
struct TimelineInspectItem {
    id: u64,
    name: String,
}

#[derive(Deserialize)]
struct PanelParams {
    #[serde(default = "default_panel_cols")]
    columns: u32,
    #[serde(default = "default_panel_rows")]
    rows: u32,
    #[serde(default = "default_panel_thickness")]
    thickness: f64,
    #[serde(default = "default_corner_radius")]
    corner_radius: f64,
    #[serde(alias = "margin_x", default = "default_padding_x")]
    padding_x: f64,
    #[serde(alias = "margin_y", default = "default_padding_y")]
    padding_y: f64,
    #[serde(default = "default_plane_xy")]
    plane: String,
    #[serde(default)]
    face: Option<FaceParam>,
    #[serde(default)]
    angle: f64,
}

fn default_panel_cols() -> u32 { 5 }
fn default_panel_rows() -> u32 { 4 }
fn default_panel_thickness() -> f64 { 5.0 }
fn default_corner_radius() -> f64 { 10.0 }
fn default_padding_x() -> f64 { 17.5 }
fn default_padding_y() -> f64 { 12.5 }
fn default_plane_xy() -> String { "xy".into() }
fn default_one() -> u32 { 1 }

#[derive(Deserialize)]
struct PegsParams {
    #[serde(default = "default_one")]
    columns: u32,
    #[serde(default = "default_one")]
    rows: u32,
    #[serde(alias = "length", default = "default_peg_length")]
    peg_length: f64,
    #[serde(alias = "width", default = "default_peg_width")]
    peg_width: f64,
    #[serde(alias = "shrink", alias = "tolerance", default = "default_clearance")]
    clearance: f64,
    #[serde(default)]
    fit: Option<String>,
    #[serde(default = "default_plane_pegs")]
    plane: String,
    #[serde(default)]
    face: Option<FaceParam>,
    #[serde(alias = "offset_x", default)]
    horizontal_offset: f64,
    #[serde(alias = "offset_y", default)]
    vertical_offset: f64,
    #[serde(default = "default_operation")]
    operation: String,
    #[serde(default = "default_true")]
    fillet: bool,
    #[serde(default)]
    angle: f64,
}

fn default_peg_length() -> f64 { 15.0 }
fn default_peg_width() -> f64 { 5.0 }
fn default_clearance() -> f64 { 0.4 }
fn default_plane_pegs() -> String { "xz".into() }
fn default_operation() -> String { "join".into() }
fn default_true() -> bool { true }

#[derive(Deserialize)]
struct SlotsParams {
    #[serde(default = "default_one")]
    columns: u32,
    #[serde(default = "default_one")]
    rows: u32,
    #[serde(default = "default_plane_slots")]
    plane: String,
    #[serde(default)]
    face: Option<FaceParam>,
    #[serde(alias = "offset_x", default = "default_padding_x")]
    horizontal_offset: f64,
    #[serde(alias = "offset_y", default = "default_padding_y")]
    vertical_offset: f64,
    #[serde(default = "default_panel_thickness")]
    depth: f64,
    #[serde(default)]
    angle: f64,
}

fn default_plane_slots() -> String { "xy".into() }

struct ResolvedFace {
    point: [f64; 3],
    normal: [f64; 3],
    body: Option<String>,
    index: Option<u64>,
}

struct FaceBounds {
    min_u: f64,
    max_u: f64,
    min_v: f64,
    max_v: f64,
    world_plane: SketchWorldPlane,
}

impl SkadisPlugin {
    fn resolve_explicit_face(face_param: Option<&FaceParam>) -> Option<ResolvedFace> {
        let param = face_param?;
        match param {
            FaceParam::Point(pt) => Some(ResolvedFace {
                point: *pt,
                normal: [0.0, 1.0, 0.0],
                body: None,
                index: None,
            }),
            FaceParam::FaceObj { point, face, body, index, surface } => {
                let pt = point.or(*face).unwrap_or([0.0, 0.0, 0.0]);
                let norm = surface.as_ref().and_then(|s| s.normal).unwrap_or([0.0, 1.0, 0.0]);
                Some(ResolvedFace {
                    point: pt,
                    normal: norm,
                    body: body.clone(),
                    index: *index,
                })
            }
            FaceParam::Array(arr) => {
                arr.first().and_then(|first| Self::resolve_explicit_face(Some(first)))
            }
        }
    }

    fn resolve_face(face_param: Option<&FaceParam>) -> Option<ResolvedFace> {
        // 1. Try directly from face_param
        if let Some(param) = face_param {
            match param {
                FaceParam::Point(pt) => {
                    return Some(ResolvedFace {
                        point: *pt,
                        normal: [0.0, 1.0, 0.0],
                        body: None,
                        index: None,
                    });
                }
                FaceParam::FaceObj { point, face, body, index, surface } => {
                    let pt = point.or(*face).unwrap_or([0.0, 0.0, 0.0]);
                    let norm = surface.as_ref().and_then(|s| s.normal).unwrap_or([0.0, 1.0, 0.0]);
                    return Some(ResolvedFace {
                        point: pt,
                        normal: norm,
                        body: body.clone(),
                        index: *index,
                    });
                }
                FaceParam::Array(arr) => {
                    if let Some(first) = arr.first() {
                        return Self::resolve_face(Some(first));
                    }
                }
            }
        }

        // 2. Fall back to current viewport selection (selection.get)
        if let Ok(sel_str) = commands::run("selection.get", "{}") {
            if let Ok(sel) = serde_json::from_str::<SelectionGetReply>(&sel_str) {
                for it in sel.items {
                    if it.kind.as_deref() == Some("face") {
                        if let Some(pt) = it.point {
                            let norm = it.surface.and_then(|s| s.normal).unwrap_or([0.0, 1.0, 0.0]);
                            return Some(ResolvedFace {
                                point: pt,
                                normal: norm,
                                body: it.body,
                                index: it.index,
                            });
                        }
                    }
                }
            }
        }

        None
    }

    fn query_selection_for_face(_near_pt: [f64; 3]) -> ([f64; 3], Option<String>, Option<u64>) {
        if let Ok(sel_str) = commands::run("selection.get", "{}") {
            if let Ok(sel) = serde_json::from_str::<SelectionGetReply>(&sel_str) {
                for it in sel.items {
                    if it.kind.as_deref() == Some("face") {
                        let n = it.surface.and_then(|s| s.normal).unwrap_or([0.0, 1.0, 0.0]);
                        return (n, it.body, it.index);
                    }
                }
            }
        }
        ([0.0, 1.0, 0.0], None, None)
    }

    fn face_plane_arg(rf: &ResolvedFace, offset: Option<&str>, project_edges: bool, name: Option<&str>) -> String {
        let mut parts = Vec::new();
        if let (Some(b), Some(idx)) = (&rf.body, rf.index) {
            parts.push(format!("\"plane\":{{\"face\":[{:.3},{:.3},{:.3}],\"body\":\"{}\",\"index\":{}}}",
                rf.point[0], rf.point[1], rf.point[2], b, idx));
        } else {
            parts.push(format!("\"plane\":{{\"face\":[{:.3},{:.3},{:.3}]}}",
                rf.point[0], rf.point[1], rf.point[2]));
        }
        if let Some(off) = offset {
            parts.push(format!("\"offset\":\"{}\"", off));
        }
        parts.push(format!("\"project_edges\":{}", project_edges));
        if let Some(n) = name {
            parts.push(format!("\"name\":\"{}\"", n));
        }
        format!("{{{}}}", parts.join(","))
    }

    fn plane_arg(plane_name: &str, offset: Option<&str>, name: Option<&str>) -> String {
        let mut parts = Vec::new();
        parts.push(format!("\"plane\":\"{}\"", plane_name.to_lowercase()));
        if let Some(off) = offset {
            parts.push(format!("\"offset\":\"{}\"", off));
        }
        if let Some(n) = name {
            parts.push(format!("\"name\":\"{}\"", n));
        }
        format!("{{{}}}", parts.join(","))
    }

    fn inspect_doc() -> Option<DocInspect> {
        let inspect_res = commands::run("document.inspect", "{}").ok()?;
        serde_json::from_str::<DocInspect>(&inspect_res).ok()
    }

    fn ensure_param(doc: Option<&DocInspect>, name: &str, expr: &str, comment: &str) {
        let exists = doc.map_or(false, |d| d.params.iter().any(|p| p.name == name));
        if exists {
            let chg_json = format!(
                "{{\"name\":\"{}\",\"expression\":\"{}\"}}",
                name, expr
            );
            let _ = commands::run("parameters.change", &chg_json);
        } else {
            let add_json = format!(
                "{{\"name\":\"{}\",\"expression\":\"{}\",\"comment\":\"{}\"}}",
                name, expr, comment
            );
            if commands::run("parameters.add", &add_json).is_err() {
                let chg_json = format!(
                    "{{\"name\":\"{}\",\"expression\":\"{}\"}}",
                    name, expr
                );
                let _ = commands::run("parameters.change", &chg_json);
            }
        }
    }

    fn next_run_index(doc: Option<&DocInspect>, sk_prefix: &str, grp_prefix: &str) -> u32 {
        let existing: Vec<&str> = doc
            .map_or(Vec::new(), |d| d.timeline.iter().map(|it| it.name.as_str()).collect());
        let mut k = 1;
        loop {
            let sk_name = if k == 1 { sk_prefix.to_string() } else { format!("{}_{}", sk_prefix, k) };
            let grp_name = if k == 1 { grp_prefix.to_string() } else { format!("{} {}", grp_prefix, k) };
            if !existing.contains(&sk_name.as_str()) && !existing.contains(&grp_name.as_str()) {
                return k;
            }
            k += 1;
        }
    }

    fn inspect_sketch_bounds(sk_id: u64) -> Option<FaceBounds> {
        let inspect_str = commands::run("sketch.inspect", &format!("{{\"sketch\":{}}}", sk_id)).ok()?;
        let info = serde_json::from_str::<SketchInspectReply>(&inspect_str).ok()?;
        let wp = info.world_plane.unwrap_or(SketchWorldPlane {
            origin: [0.0, 0.0, 0.0],
            x_dir: [1.0, 0.0, 0.0],
            y_dir: [0.0, 1.0, 0.0],
        });

        let mut min_u = f64::MAX;
        let mut max_u = f64::MIN;
        let mut min_v = f64::MAX;
        let mut max_v = f64::MIN;
        let mut has_points = false;

        for pt in info.points {
            if pt.id.as_deref() == Some("origin") {
                continue;
            }
            if let Some([u, v]) = pt.at {
                if u < min_u { min_u = u; }
                if u > max_u { max_u = u; }
                if v < min_v { min_v = v; }
                if v > max_v { max_v = v; }
                has_points = true;
            }
        }

        if has_points && min_u < max_u && min_v < max_v {
            Some(FaceBounds {
                min_u,
                max_u,
                min_v,
                max_v,
                world_plane: wp,
            })
        } else {
            None
        }
    }

    fn compute_pegs_grid(
        min_u: f64,
        max_u: f64,
        min_v: f64,
        max_v: f64,
        cols: u32,
        rows: u32,
    ) -> Vec<(f64, f64)> {
        let cu = (min_u + max_u) / 2.0;
        let cv = (min_v + max_v) / 2.0;

        let c_count = cols.max(1);
        let r_count = rows.max(1);

        let pitch = 20.0;

        let mut raw_points = Vec::new();
        for c in 0..c_count {
            for r in 0..r_count {
                if (c + r) % 2 == 0 {
                    raw_points.push(((c as f64) * pitch, (r as f64) * pitch));
                }
            }
        }

        if raw_points.is_empty() {
            return vec![(cu, cv)];
        }

        let mut min_x = f64::MAX;
        let mut max_x = f64::MIN;
        let mut min_y = f64::MAX;
        let mut max_y = f64::MIN;

        for &(x, y) in &raw_points {
            if x < min_x { min_x = x; }
            if x > max_x { max_x = x; }
            if y < min_y { min_y = y; }
            if y > max_y { max_y = y; }
        }

        let cx = (min_x + max_x) / 2.0;
        let cy = (min_y + max_y) / 2.0;

        raw_points
            .into_iter()
            .map(|(x, y)| (cu + (x - cx), cv + (y - cy)))
            .collect()
    }

    fn compute_slots_grid(
        min_u: f64,
        max_u: f64,
        min_v: f64,
        max_v: f64,
        cols: u32,
        rows: u32,
    ) -> Vec<(f64, f64)> {
        Self::compute_pegs_grid(min_u, max_u, min_v, max_v, cols, rows)
    }

    fn run_panel(params_str: &str) -> Result<String, PluginError> {
        let p: PanelParams = serde_json::from_str(params_str).unwrap_or(PanelParams {
            columns: 5,
            rows: 4,
            thickness: 5.0,
            corner_radius: 10.0,
            padding_x: 17.5,
            padding_y: 12.5,
            plane: "xy".into(),
            face: None,
            angle: 0.0,
        });

        let pad_x = p.padding_x.max(0.0);
        let pad_y = p.padding_y.max(0.0);

        let cols = p.columns.max(1);
        let rows = p.rows.max(1);

        let cx_0 = pad_x + 2.5;
        let cy_0 = pad_y + 7.5;

        let width = ((cols - 1) as f64) * 40.0 + 2.0 * cx_0;
        let height = ((rows - 1) as f64) * 20.0 + 2.0 * cy_0;

        // 0. Inspect document parameters
        let doc = Self::inspect_doc();
        let k = Self::next_run_index(doc.as_ref(), "SkadisPanelSketch", "Skådis Board");
        let suffix = if k == 1 { "".to_string() } else { format!("_{}", k) };
        let grp_suffix = if k == 1 { "".to_string() } else { format!(" {}", k) };
        let panel_sk_name = format!("SkadisPanelSketch{}", suffix);
        let panel_ext_name = format!("SkadisPanelExtrude{}", suffix);
        let group_name = format!("Skådis Board{}", grp_suffix);

        Self::ensure_param(doc.as_ref(), "skadis_panel_thickness", &format!("{:.2} mm", p.thickness), "Skådis panel thickness");

        // 1. Create sketch on picked face or specified plane (with optional angle)
        let pl_str = p.plane.to_lowercase();
        let rad = p.angle.to_radians();
        let cos_a = rad.cos();
        let sin_a = rad.sin();

        let sk_create_cmd = if let Some(resolved) = Self::resolve_explicit_face(p.face.as_ref()) {
            if p.angle.abs() < 0.001 {
                Self::face_plane_arg(&resolved, None, false, Some(&panel_sk_name))
            } else {
                let n = resolved.normal;
                let up = if n[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
                let cx = up[1] * n[2] - up[2] * n[1];
                let cy = up[2] * n[0] - up[0] * n[2];
                let cz = up[0] * n[1] - up[1] * n[0];
                let len = (cx * cx + cy * cy + cz * cz).sqrt().max(1e-6);
                let x0 = [cx / len, cy / len, cz / len];
                let y0 = [
                    n[1] * x0[2] - n[2] * x0[1],
                    n[2] * x0[0] - n[0] * x0[2],
                    n[0] * x0[1] - n[1] * x0[0],
                ];
                let x_dir = [
                    x0[0] * cos_a + y0[0] * sin_a,
                    x0[1] * cos_a + y0[1] * sin_a,
                    x0[2] * cos_a + y0[2] * sin_a,
                ];
                let y_dir = [
                    -x0[0] * sin_a + y0[0] * cos_a,
                    -x0[1] * sin_a + y0[1] * cos_a,
                    -x0[2] * sin_a + y0[2] * cos_a,
                ];
                format!(
                    "{{\"plane\":{{\"origin\":[{:.6},{:.6},{:.6}],\"x_dir\":[{:.6},{:.6},{:.6}],\"y_dir\":[{:.6},{:.6},{:.6}]}},\"name\":\"{}\"}}",
                    resolved.point[0], resolved.point[1], resolved.point[2],
                    x_dir[0], x_dir[1], x_dir[2],
                    y_dir[0], y_dir[1], y_dir[2],
                    panel_sk_name
                )
            }
        } else {
            let (x_dir, y_dir) = match pl_str.as_str() {
                "xz" => {
                    ([cos_a, 0.0, -sin_a], [-sin_a, 0.0, -cos_a])
                }
                "yz" => {
                    ([0.0, cos_a, sin_a], [0.0, -sin_a, cos_a])
                }
                _ => {
                    ([cos_a, sin_a, 0.0], [-sin_a, cos_a, 0.0])
                }
            };
            format!(
                "{{\"plane\":{{\"origin\":[0.0,0.0,0.0],\"x_dir\":[{:.6},{:.6},{:.6}],\"y_dir\":[{:.6},{:.6},{:.6}]}},\"name\":\"{}\"}}",
                x_dir[0], x_dir[1], x_dir[2], y_dir[0], y_dir[1], y_dir[2], panel_sk_name
            )
        };
        let sk_res = commands::run("sketch.create", &sk_create_cmd)?;
        #[derive(Deserialize)]
        struct SketchRes { sketch: u64 }
        let sk_obj: SketchRes = serde_json::from_str(&sk_res).map_err(|e| {
            craft::plugin::types::PluginError::Trap(format!("Failed to parse sketch.create: {}", e))
        })?;
        let sk_id = sk_obj.sketch;

        // 2. Outer border (rounded or sharp corners)
        if p.corner_radius > 0.001 {
            let rect_params = format!(
                "{{\"sketch\":{},\"p0\":[0.0,0.0],\"p1\":[{:.3},{:.3}],\"radius\":{:.3}}}",
                sk_id, width, height, p.corner_radius
            );
            commands::run("sketch.rectangle.rounded", &rect_params)?;
        } else {
            let rect_params = format!(
                "{{\"sketch\":{},\"p0\":[0.0,0.0],\"p1\":[{:.3},{:.3}]}}",
                sk_id, width, height
            );
            commands::run("sketch.rectangle.two_point", &rect_params)?;
        }

        // 3. Staggered slots
        let mut slot_count = 0;
        for r in 0..rows {
            let cy = cy_0 + (r as f64) * 20.0;
            let row_offset = if r % 2 != 0 { 20.0 } else { 0.0 };
            for c in 0..cols {
                let cx = cx_0 + (c as f64) * 40.0 + row_offset;
                if cx <= width - cx_0 + 0.1 {
                    let p0_y = cy - 7.5;
                    let p1_y = cy + 7.5;
                    let slot_params = format!(
                        "{{\"sketch\":{},\"p0\":[{:.3},{:.3}],\"p1\":[{:.3},{:.3}],\"width\":5.0}}",
                        sk_id, cx, p0_y, cx, p1_y
                    );
                    commands::run("sketch.slot.overall", &slot_params)?;
                    slot_count += 1;
                }
            }
        }

        // 4. Finish sketch
        commands::run("sketch.finish", &format!("{{\"sketch\":{}}}", sk_id))?;

        // 5. Extrude panel with through holes
        let extrude_params = format!(
            "{{\"name\":\"{}\",\"sketch\":{},\"distance\":\"skadis_panel_thickness\"}}",
            panel_ext_name, sk_id
        );
        let ext_res = commands::run("solid.extrude", &extrude_params)?;
        if let Ok(ext_obj) = serde_json::from_str::<FeatureResult>(&ext_res) {
            let group_cmd = format!(
                "{{\"name\":\"{}\",\"features\":[{},{}]}}",
                group_name, sk_id, ext_obj.feature
            );
            let _ = commands::run("timeline.group", &group_cmd);
        }

        let result_json = format!(
            "{{\"status\":\"ok\",\"columns\":{},\"rows\":{},\"slots\":{},\"width\":{:.2},\"height\":{:.2},\"thickness\":{:.2},\"padding_x\":{:.2},\"padding_y\":{:.2},\"extrude\":{}}}",
            cols, rows, slot_count, width, height, p.thickness, pad_x, pad_y, ext_res
        );
        Ok(result_json)
    }

    fn run_pegs(params_str: &str) -> Result<String, PluginError> {
        let p: PegsParams = serde_json::from_str(params_str).unwrap_or(PegsParams {
            columns: 1,
            rows: 1,
            peg_length: 15.0,
            peg_width: 5.0,
            clearance: 0.4,
            fit: None,
            plane: "xz".into(),
            face: None,
            horizontal_offset: 0.0,
            vertical_offset: 0.0,
            operation: "join".into(),
            fillet: true,
            angle: 0.0,
        });

        let (base_l, base_w, clear) = if let Some(ref fit_str) = p.fit {
            let f = fit_str.to_lowercase();
            if f.contains("snug") {
                (15.0, 5.0, 0.0)
            } else if f.contains("loose") {
                (15.0, 5.0, 1.0)
            } else if f.contains("normal") {
                (15.0, 5.0, 0.5)
            } else {
                (p.peg_length, p.peg_width, p.clearance)
            }
        } else {
            (p.peg_length, p.peg_width, p.clearance)
        };

        let fit_w = (base_w - clear).max(1.0);
        let fit_l = (base_l - clear).max(2.0);

        // 0. Inspect document parameters
        let doc = Self::inspect_doc();
        let k = Self::next_run_index(doc.as_ref(), "SkadisPegStemsSketch", "Skådis Peg");
        let suffix = if k == 1 { "".to_string() } else { format!("_{}", k) };
        let grp_suffix = if k == 1 { "".to_string() } else { format!(" {}", k) };
        let stem_sk_name = format!("SkadisPegStemsSketch{}", suffix);
        let stem_ext_name = format!("SkadisPegStemsExtrude{}", suffix);
        let hook_sk_name = format!("SkadisPegHooksSketch{}", suffix);
        let hook_ext_name = format!("SkadisPegHooksExtrude{}", suffix);
        let group_name = format!("Skådis Peg{}", grp_suffix);

        // 0b. Ensure model parameters
        Self::ensure_param(doc.as_ref(), "skadis_stem_length", "5.2 mm", "Skådis peg stem standoff length");
        Self::ensure_param(doc.as_ref(), "skadis_hook_depth", "5.0 mm", "Skådis peg hook thickness");
        Self::ensure_param(doc.as_ref(), "skadis_peg_width", &format!("{:.2} mm", fit_w), "Skådis peg fit width");
        Self::ensure_param(doc.as_ref(), "skadis_peg_length", &format!("{:.2} mm", fit_l), "Skådis peg fit length");

        let resolved = match Self::resolve_face(p.face.as_ref()) {
            Some(rf) => rf,
            None => {
                return Ok("{\"status\":\"ok\",\"pegs_count\":0,\"message\":\"Select a planar face in the viewport\"}".into());
            }
        };
        let op = if p.operation == "new" { "new" } else { "join" };

        // Inspect face bounds via temporary sketch with project_edges: true
        let temp_arg = Self::face_plane_arg(&resolved, None, true, None);
        let mut face_bounds = None;
        if let Ok(sk_res) = commands::run("sketch.create", &temp_arg) {
            #[derive(Deserialize)]
            struct SketchRes { sketch: u64 }
            if let Ok(sk_obj) = serde_json::from_str::<SketchRes>(&sk_res) {
                face_bounds = Self::inspect_sketch_bounds(sk_obj.sketch);
                let _ = commands::run("sketch.cancel", "{}");
            }
        }

        let fb = match face_bounds {
            Some(fb) => fb,
            None => {
                return Ok("{\"status\":\"ok\",\"pegs_count\":0,\"message\":\"Could not determine face boundary\"}".into());
            }
        };

        let positions = Self::compute_pegs_grid(
            fb.min_u,
            fb.max_u,
            fb.min_v,
            fb.max_v,
            p.columns,
            p.rows,
        );

        if positions.is_empty() {
            return Ok("{\"status\":\"ok\",\"pegs_count\":0,\"message\":\"No pegs to place\"}".into());
        }

        let wp = fb.world_plane;

        let y_down = if wp.y_dir[2].abs() > 0.5 {
            wp.y_dir[2] < 0.0
        } else {
            wp.y_dir[1] < 0.0
        };

        let face_cu = (fb.min_u + fb.max_u) / 2.0;
        let face_cv = (fb.min_v + fb.max_v) / 2.0;
        let grid_rad = p.angle.to_radians();
        let grid_cos = grid_rad.cos();
        let grid_sin = grid_rad.sin();

        // Effective orientation angle for the peg hook & stem:
        // When y_down is true, base angle has 180° flip so hook points UP.
        let peg_deg = p.angle + if y_down { 180.0 } else { 0.0 };
        let peg_rad = peg_deg.to_radians();
        let peg_cos = peg_rad.cos();
        let peg_sin = peg_rad.sin();

        // 1. Create Sketch_Stems (attached to face with project_edges: false)
        let stem_plane_arg = Self::face_plane_arg(&resolved, None, false, Some(&stem_sk_name));

        let sk_res1 = commands::run("sketch.create", &stem_plane_arg)?;
        #[derive(Deserialize)]
        struct SketchRes { sketch: u64 }
        let sk_stem: SketchRes = serde_json::from_str(&sk_res1).map_err(|e| {
            craft::plugin::types::PluginError::Trap(format!("Failed to create stems sketch: {}", e))
        })?;
        let sk_stem_id = sk_stem.sketch;

        let half_w = fit_w / 2.0;
        let h_half = fit_l / 2.0;

        for &(u, v) in &positions {
            let du = (u - face_cu) + p.horizontal_offset;
            let dv = (v - face_cv) + p.vertical_offset;
            let u_center = face_cu + du * grid_cos - dv * grid_sin;
            let v_center = face_cv + du * grid_sin + dv * grid_cos;

            let rot = |x: f64, y: f64| -> (f64, f64) {
                let dx = x - u_center;
                let dy = y - v_center;
                (u_center + dx * peg_cos - dy * peg_sin, v_center + dx * peg_sin + dy * peg_cos)
            };

            // Stem bottom arc (semi-circle of radius half_w at bottom of hook)
            let (a_start_u, a_start_v) = rot(u_center + half_w, v_center - h_half + half_w);
            let (a_thru_u, a_thru_v) = rot(u_center, v_center - h_half);
            let (a_end_u, a_end_v) = rot(u_center - half_w, v_center - h_half + half_w);

            let arc_params = format!(
                "{{\"sketch\":{},\"start\":[{:.3},{:.3}],\"through\":[{:.3},{:.3}],\"end\":[{:.3},{:.3}]}}",
                sk_stem_id, a_start_u, a_start_v, a_thru_u, a_thru_v, a_end_u, a_end_v
            );
            commands::run("sketch.arc.three_point", &arc_params)?;

            // Side lines and flat cut across at v_center
            let (l0_u, l0_v) = (a_start_u, a_start_v);
            let (l1_u, l1_v) = rot(u_center + half_w, v_center);
            let (l2_u, l2_v) = rot(u_center - half_w, v_center);
            let (l3_u, l3_v) = (a_end_u, a_end_v);

            let line_params = format!(
                "{{\"sketch\":{},\"points\":[[{:.3},{:.3}],[{:.3},{:.3}],[{:.3},{:.3}],[{:.3},{:.3}]],\"closed\":false}}",
                sk_stem_id, l0_u, l0_v, l1_u, l1_v, l2_u, l2_v, l3_u, l3_v
            );
            commands::run("sketch.line", &line_params)?;
        }

        commands::run("sketch.finish", &format!("{{\"sketch\":{}}}", sk_stem_id))?;

        let ext_stem_cmd = format!(
            "{{\"name\":\"{}\",\"sketch\":{},\"distance\":\"skadis_stem_length\",\"operation\":\"{}\"}}",
            stem_ext_name, sk_stem_id, op
        );
        let ext_stem_res = commands::run("solid.extrude", &ext_stem_cmd)?;
        let ext_stem: FeatureResult = serde_json::from_str(&ext_stem_res).map_err(|e| {
            craft::plugin::types::PluginError::Trap(format!("Failed to parse stems extrude: {}", e))
        })?;

        // 2. Create Sketch_Hooks (offset by skadis_stem_length along face normal, project_edges: false)
        let hook_plane_arg = Self::face_plane_arg(&resolved, Some("skadis_stem_length"), false, Some(&hook_sk_name));

        let sk_res2 = commands::run("sketch.create", &hook_plane_arg)?;
        let sk_hook: SketchRes = serde_json::from_str(&sk_res2).map_err(|e| {
            craft::plugin::types::PluginError::Trap(format!("Failed to create hooks sketch: {}", e))
        })?;
        let sk_hook_id = sk_hook.sketch;

        for &(u, v) in &positions {
            let du = (u - face_cu) + p.horizontal_offset;
            let dv = (v - face_cv) + p.vertical_offset;
            let u_center = face_cu + du * grid_cos - dv * grid_sin;
            let v_center = face_cv + du * grid_sin + dv * grid_cos;

            let rot = |x: f64, y: f64| -> (f64, f64) {
                let dx = x - u_center;
                let dy = y - v_center;
                (u_center + dx * peg_cos - dy * peg_sin, v_center + dx * peg_sin + dy * peg_cos)
            };

            let (hk_p0_u, hk_p0_v) = rot(u_center, v_center - h_half);
            let (hk_p1_u, hk_p1_v) = rot(u_center, v_center + h_half);

            let slot_cmd = format!(
                "{{\"sketch\":{},\"p0\":[{:.3},{:.3}],\"p1\":[{:.3},{:.3}],\"width\":{:.3}}}",
                sk_hook_id, hk_p0_u, hk_p0_v, hk_p1_u, hk_p1_v, fit_w
            );
            commands::run("sketch.slot.overall", &slot_cmd)?;
        }

        commands::run("sketch.finish", &format!("{{\"sketch\":{}}}", sk_hook_id))?;

        let ext_hook_cmd = format!(
            "{{\"name\":\"{}\",\"sketch\":{},\"distance\":\"skadis_hook_depth\",\"operation\":\"join\"}}",
            hook_ext_name, sk_hook_id
        );
        let ext_hook_res = commands::run("solid.extrude", &ext_hook_cmd)?;
        let ext_hook: FeatureResult = serde_json::from_str(&ext_hook_res).map_err(|e| {
            craft::plugin::types::PluginError::Trap(format!("Failed to parse hooks extrude: {}", e))
        })?;

        // 3. Group all into a single timeline folder
        let group_cmd = format!(
            "{{\"name\":\"{}\",\"features\":[{},{},{},{}]}}",
            group_name, sk_stem_id, ext_stem.feature, sk_hook_id, ext_hook.feature
        );
        let _ = commands::run("timeline.group", &group_cmd);

        let res = format!(
            "{{\"status\":\"ok\",\"pegs_count\":{},\"width\":{:.2},\"length\":{:.2},\"clearance\":{:.2}}}",
            positions.len(), fit_w, fit_l, clear
        );
        Ok(res)
    }

    fn run_slots(params_str: &str) -> Result<String, PluginError> {
        let p: SlotsParams = serde_json::from_str(params_str).unwrap_or(SlotsParams {
            columns: 1,
            rows: 1,
            plane: "xy".into(),
            face: None,
            horizontal_offset: 17.5,
            vertical_offset: 12.5,
            depth: 5.0,
            angle: 0.0,
        });

        // 0. Inspect document parameters
        let doc = Self::inspect_doc();
        let k = Self::next_run_index(doc.as_ref(), "SkadisSlotsSketch", "Skådis Slots");
        let suffix = if k == 1 { "".to_string() } else { format!("_{}", k) };
        let grp_suffix = if k == 1 { "".to_string() } else { format!(" {}", k) };
        let slots_sk_name = format!("SkadisSlotsSketch{}", suffix);
        let slots_cut_name = format!("SkadisSlotsCut{}", suffix);
        let group_name = format!("Skådis Slots{}", grp_suffix);

        // 0b. Ensure model parameter (standard 5.0 mm for Skådis slots)
        Self::ensure_param(doc.as_ref(), "skadis_slot_depth", "5.0 mm", "Skådis standard slot cut depth (5.0 mm)");

        let resolved = match Self::resolve_face(p.face.as_ref()) {
            Some(rf) => rf,
            None => {
                return Ok("{\"status\":\"ok\",\"slots_count\":0,\"message\":\"Select a planar face in the viewport\"}".into());
            }
        };

        // Inspect face bounds via temporary sketch with project_edges: true
        let temp_arg = Self::face_plane_arg(&resolved, None, true, None);
        let mut face_bounds = None;
        if let Ok(sk_res) = commands::run("sketch.create", &temp_arg) {
            #[derive(Deserialize)]
            struct SketchRes { sketch: u64 }
            if let Ok(sk_obj) = serde_json::from_str::<SketchRes>(&sk_res) {
                face_bounds = Self::inspect_sketch_bounds(sk_obj.sketch);
                let _ = commands::run("sketch.cancel", "{}");
            }
        }

        let fb = match face_bounds {
            Some(fb) => fb,
            None => {
                return Ok("{\"status\":\"ok\",\"slots_count\":0,\"message\":\"Could not determine face boundary\"}".into());
            }
        };

        let positions = Self::compute_slots_grid(
            fb.min_u,
            fb.max_u,
            fb.min_v,
            fb.max_v,
            p.columns,
            p.rows,
        );

        if positions.is_empty() {
            return Ok("{\"status\":\"ok\",\"slots_count\":0,\"message\":\"No slots to place\"}".into());
        }

        // Create slot sketch with project_edges: false (so only slots are extruded cut)
        let plane_arg = Self::face_plane_arg(&resolved, None, false, Some(&slots_sk_name));

        let sk_res = commands::run("sketch.create", &plane_arg)?;
        #[derive(Deserialize)]
        struct SketchRes { sketch: u64 }
        let sk_obj: SketchRes = serde_json::from_str(&sk_res).map_err(|e| {
            craft::plugin::types::PluginError::Trap(format!("Failed to parse sketch.create: {}", e))
        })?;
        let sk_id = sk_obj.sketch;

        let face_cu = (fb.min_u + fb.max_u) / 2.0;
        let face_cv = (fb.min_v + fb.max_v) / 2.0;
        let rad = p.angle.to_radians();
        let cos_a = rad.cos();
        let sin_a = rad.sin();

        let mut count = 0;
        for (u, v) in positions {
            let du = (u - face_cu) + p.horizontal_offset;
            let dv = (v - face_cv) + p.vertical_offset;
            let cu = face_cu + du * cos_a - dv * sin_a;
            let cv = face_cv + du * sin_a + dv * cos_a;

            let p0_u = cu - 7.5 * (-sin_a);
            let p0_v = cv - 7.5 * (cos_a);
            let p1_u = cu + 7.5 * (-sin_a);
            let p1_v = cv + 7.5 * (cos_a);

            let slot_params = format!(
                "{{\"sketch\":{},\"p0\":[{:.3},{:.3}],\"p1\":[{:.3},{:.3}],\"width\":5.0}}",
                sk_id, p0_u, p0_v, p1_u, p1_v
            );
            commands::run("sketch.slot.overall", &slot_params)?;
            count += 1;
        }

        commands::run("sketch.finish", &format!("{{\"sketch\":{}}}", sk_id))?;

        // Extrude cut
        let mut ext_params = format!(
            "{{\"name\":\"{}\",\"sketch\":{},\"distance\":\"-skadis_slot_depth\",\"operation\":\"cut\"}}",
            slots_cut_name, sk_id
        );
        let mut ext_res = commands::run("solid.extrude", &ext_params)?;
        if ext_res.contains("removes no material") {
            ext_params = format!(
                "{{\"name\":\"{}\",\"sketch\":{},\"distance\":\"skadis_slot_depth\",\"operation\":\"cut\"}}",
                slots_cut_name, sk_id
            );
            ext_res = commands::run("solid.extrude", &ext_params)?;
        }

        if let Ok(ext_obj) = serde_json::from_str::<FeatureResult>(&ext_res) {
            let group_cmd = format!(
                "{{\"name\":\"{}\",\"features\":[{},{}]}}",
                group_name, sk_id, ext_obj.feature
            );
            let _ = commands::run("timeline.group", &group_cmd);
        }

        let res = format!(
            "{{\"status\":\"ok\",\"slots_count\":{},\"extrude\":{}}}",
            count, ext_res
        );
        Ok(res)
    }
}

impl Guest for SkadisPlugin {
    fn execute(entry: _rt::String, params: _rt::String) -> Result<_rt::String, PluginError> {
        match entry.as_str() {
            "skadis-panel" => Self::run_panel(&params),
            "skadis-pegs" => Self::run_pegs(&params),
            "skadis-slots" => Self::run_slots(&params),
            _ => Err(PluginError::InvalidManifest(craft::plugin::types::FieldFailure {
                field: "entry".into(),
                reason: format!("Unknown entry: {}", entry),
            })),
        }
    }
}

export!(SkadisPlugin);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_face() {
        let json = r#"{"face": [{"point": [42.5, 0.0, 61.389]}]}"#;
        let p: Result<PegsParams, _> = serde_json::from_str(json);
        println!("Parse result: {:?}", p.is_ok());
        if let Ok(p) = p {
            println!("Face param: {:?}", p.face);
            let rf = SkadisPlugin::resolve_face(p.face.as_ref());
            println!("Resolved face: {:?}", rf.is_some());
            if let Some(rf) = rf {
                println!("RF point: {:?}", rf.point);
            }
        }
    }
}
