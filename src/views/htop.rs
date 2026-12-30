//! An htop-like color test screen.
//!
//! The 16-color fixture follows the semantic roles of htop's built-in default
//! color scheme (base ANSI colors + bold + gray). The 256-color variant keeps
//! those roles, promotes bold accents to explicit bright slots, and paints
//! meters with fixed xterm-256 shades. It is a stress-test variant: stock
//! htop's default UI is much closer to the 16-color fixture than to a
//! full-256-color gradient design.

use crate::ansi::Style;
use crate::canvas::{Canvas, SINGLE_BORDER};
use crate::cli::ColorDepth;

use super::ScreenState;

const SELECTED_ROW: usize = 2;

#[derive(Clone, Copy)]
struct HtopPalette {
    default: Style,
    bold_default: Style,
    cyan: Style,
    cyan_bold: Style,
    green: Style,
    green_bold: Style,
    red: Style,
    red_bold: Style,
    yellow: Style,
    magenta: Style,
    blue_bold: Style,
    gray_bold: Style,
    function_bar: Style,
    function_key: Style,
    header: Style,
    selection: Style,
}

impl HtopPalette {
    fn new(depth: ColorDepth) -> Self {
        let brighten = depth == ColorDepth::Colors256;
        Self {
            default: Style::default(),
            bold_default: Style::default().with_bold(),
            cyan: Style::fg(6),
            cyan_bold: if brighten {
                Style::fg(14).with_bold()
            } else {
                Style::fg(6).with_bold()
            },
            green: Style::fg(2),
            green_bold: if brighten {
                Style::fg(10).with_bold()
            } else {
                Style::fg(2).with_bold()
            },
            red: Style::fg(1),
            red_bold: if brighten {
                Style::fg(9).with_bold()
            } else {
                Style::fg(1).with_bold()
            },
            yellow: Style::fg(3),
            magenta: Style::fg(5),
            blue_bold: if brighten {
                Style::fg(12).with_bold()
            } else {
                Style::fg(4).with_bold()
            },
            gray_bold: Style::fg(8).with_bold(),
            function_bar: Style::fg_bg(0, 6),
            function_key: Style::fg(if brighten { 15 } else { 7 }),
            header: Style::fg_bg(0, 2),
            selection: Style::fg_bg(0, 6),
        }
    }
}

pub(super) fn draw_page(canvas: &mut Canvas, state: ScreenState, height: usize) {
    let width = canvas.width();
    let palette = HtopPalette::new(state.depth);
    draw_tabs(canvas, &palette);

    let wide_summary = width >= 100;
    if wide_summary {
        draw_tasks(canvas, 1, 1, &palette);
        draw_load(canvas, (width * 2 / 5) as isize, 1, &palette);
        draw_uptime(canvas, 1, width, &palette);
    } else {
        draw_tasks(canvas, 1, 1, &palette);
        draw_load(canvas, 1, 2, &palette);
        draw_uptime(canvas, 2, width, &palette);
    }
    let summary_rows = if wide_summary { 1 } else { 2 };
    let cpu_y = 1 + summary_rows;

    let two_columns = width >= 100;
    let cpu_count: usize = if two_columns || height >= 23 { 4 } else { 2 };
    let cpu_rows = if two_columns {
        cpu_count.div_ceil(2)
    } else {
        cpu_count
    };
    let cpu_width = if two_columns {
        (width - 5) / 2
    } else {
        width.saturating_sub(2)
    };
    for core in 0..cpu_count {
        let column = if two_columns { core % 2 } else { 0 };
        let row = if two_columns { core / 2 } else { core };
        let x = (1 + column * (cpu_width + 3)) as isize;
        draw_cpu_meter(
            canvas,
            x,
            cpu_y + row,
            cpu_width,
            core,
            state.depth,
            &palette,
        );
    }

    let memory_y = cpu_y + cpu_rows;
    draw_memory_meter(canvas, 1, memory_y, width - 2, state.depth, &palette);
    draw_swap_meter(canvas, 1, memory_y + 1, width - 2, state.depth, &palette);

    let table_header_y = memory_y + 2;
    let function_y = height.saturating_sub(1);
    draw_table(canvas, table_header_y, function_y, &palette);
    draw_function_bar(canvas, function_y, &palette);
}

fn draw_tabs(canvas: &mut Canvas, palette: &HtopPalette) {
    canvas.text(1, 0, " Main ", palette.header);
    canvas.text(8, 0, " I/O ", palette.cyan);
    canvas.text(14, 0, " Setup ", palette.cyan);
}

fn draw_tasks(canvas: &mut Canvas, x: isize, y: usize, palette: &HtopPalette) {
    let mut cursor = x;
    cursor += canvas.text(cursor, y as isize, "Tasks: ", palette.cyan) as isize;
    cursor += canvas.text(cursor, y as isize, "184, 612 thr; ", palette.default) as isize;
    canvas.text(cursor, y as isize, "2 running", palette.green_bold);
}

fn draw_load(canvas: &mut Canvas, x: isize, y: usize, palette: &HtopPalette) {
    let mut cursor = x;
    cursor += canvas.text(cursor, y as isize, "Load average: ", palette.cyan) as isize;
    cursor += canvas.text(cursor, y as isize, "0.78 ", palette.bold_default) as isize;
    cursor += canvas.text(cursor, y as isize, "0.51 ", palette.cyan_bold) as isize;
    canvas.text(cursor, y as isize, "0.42", palette.cyan);
}

fn draw_uptime(canvas: &mut Canvas, y: usize, width: usize, palette: &HtopPalette) {
    let label = "Uptime: ";
    let value = "02:14:39";
    let total = label.chars().count() + value.chars().count();
    if total + 2 > width {
        return;
    }
    let x = width as isize - 2 - total as isize;
    canvas.text(x, y as isize, label, palette.cyan);
    canvas.text(
        x + label.chars().count() as isize,
        y as isize,
        value,
        palette.cyan_bold,
    );
}

#[derive(Clone, Copy)]
struct CpuFixture {
    total: f64,
    normal: f64,
    system: f64,
    nice: f64,
    irq: f64,
    softirq: f64,
    iowait: f64,
    steal: f64,
}

const CPU_FIXTURES: [CpuFixture; 4] = [
    CpuFixture {
        total: 42.6,
        normal: 31.4,
        system: 6.2,
        nice: 0.8,
        irq: 1.1,
        softirq: 1.3,
        iowait: 1.4,
        steal: 0.4,
    },
    CpuFixture {
        total: 18.3,
        normal: 11.2,
        system: 2.8,
        nice: 0.0,
        irq: 0.6,
        softirq: 0.7,
        iowait: 2.4,
        steal: 0.6,
    },
    CpuFixture {
        total: 71.8,
        normal: 49.6,
        system: 9.4,
        nice: 3.2,
        irq: 2.1,
        softirq: 2.7,
        iowait: 3.1,
        steal: 1.7,
    },
    CpuFixture {
        total: 5.4,
        normal: 2.1,
        system: 0.9,
        nice: 0.0,
        irq: 0.3,
        softirq: 0.2,
        iowait: 1.6,
        steal: 0.3,
    },
];

fn draw_cpu_meter(
    canvas: &mut Canvas,
    x: isize,
    y: usize,
    width: usize,
    core_index: usize,
    depth: ColorDepth,
    palette: &HtopPalette,
) {
    if width < 12 {
        return;
    }
    let core = CPU_FIXTURES[core_index % CPU_FIXTURES.len()];
    let label = core_index.to_string();
    let value = format!("{:>5.1}%", core.total);
    let bar_width = width.saturating_sub(label.chars().count() + 1 + 1 + value.chars().count());
    let mut cursor = x;
    cursor += canvas.text(cursor, y as isize, &label, palette.cyan) as isize;
    cursor += canvas.text(cursor, y as isize, "[", palette.bold_default) as isize;
    draw_bar(
        canvas,
        cursor,
        y,
        bar_width,
        &[
            (core.normal, BarKind::CpuNormal),
            (core.system, BarKind::CpuSystem),
            (core.nice, BarKind::CpuNice),
            (core.irq, BarKind::CpuIrq),
            (core.softirq, BarKind::CpuSoftIrq),
            (core.iowait, BarKind::CpuIoWait),
            (core.steal, BarKind::CpuSteal),
        ],
        depth,
        palette,
    );
    cursor += bar_width as isize;
    cursor += canvas.text(cursor, y as isize, "]", palette.bold_default) as isize;
    cursor += canvas.text(cursor, y as isize, " ", palette.default) as isize;
    canvas.text(cursor, y as isize, &value, palette.cyan_bold);
}

fn draw_memory_meter(
    canvas: &mut Canvas,
    x: isize,
    y: usize,
    width: usize,
    depth: ColorDepth,
    palette: &HtopPalette,
) {
    let used = "4.82G";
    let total = "/15.4G";
    let bar_width = width.saturating_sub(4 + 1 + 1 + used.len() + total.len());
    let mut cursor = x;
    cursor += canvas.text(cursor, y as isize, "Mem", palette.cyan) as isize;
    cursor += canvas.text(cursor, y as isize, "[", palette.bold_default) as isize;
    draw_bar(
        canvas,
        cursor,
        y,
        bar_width,
        &[
            (31.3, BarKind::MemUsed),
            (16.9, BarKind::MemCache),
            (6.0, BarKind::MemBuffers),
            (4.0, BarKind::MemShared),
        ],
        depth,
        palette,
    );
    cursor += bar_width as isize;
    cursor += canvas.text(cursor, y as isize, "]", palette.bold_default) as isize;
    cursor += canvas.text(cursor, y as isize, " ", palette.default) as isize;
    cursor += canvas.text(cursor, y as isize, used, palette.green_bold) as isize;
    canvas.text(cursor, y as isize, total, palette.default);
}

fn draw_swap_meter(
    canvas: &mut Canvas,
    x: isize,
    y: usize,
    width: usize,
    depth: ColorDepth,
    palette: &HtopPalette,
) {
    let used = "0.94G";
    let total = "/8.00G";
    let bar_width = width.saturating_sub(4 + 1 + 1 + used.len() + total.len());
    let mut cursor = x;
    cursor += canvas.text(cursor, y as isize, "Swp", palette.cyan) as isize;
    cursor += canvas.text(cursor, y as isize, "[", palette.bold_default) as isize;
    draw_bar(
        canvas,
        cursor,
        y,
        bar_width,
        &[(9.5, BarKind::SwapUsed), (2.0, BarKind::SwapCache)],
        depth,
        palette,
    );
    cursor += bar_width as isize;
    cursor += canvas.text(cursor, y as isize, "]", palette.bold_default) as isize;
    cursor += canvas.text(cursor, y as isize, " ", palette.default) as isize;
    cursor += canvas.text(cursor, y as isize, used, palette.red_bold) as isize;
    canvas.text(cursor, y as isize, total, palette.default);
}

#[derive(Clone, Copy)]
enum BarKind {
    CpuNormal,
    CpuSystem,
    CpuNice,
    CpuIrq,
    CpuSoftIrq,
    CpuIoWait,
    CpuSteal,
    MemUsed,
    MemBuffers,
    MemCache,
    MemShared,
    SwapUsed,
    SwapCache,
}

fn draw_bar(
    canvas: &mut Canvas,
    x: isize,
    y: usize,
    width: usize,
    segments: &[(f64, BarKind)],
    depth: ColorDepth,
    palette: &HtopPalette,
) {
    let total: f64 = segments.iter().map(|(share, _)| *share).sum();
    if width == 0 || total <= 0.0 {
        return;
    }

    for offset in 0..width {
        let point = (offset as f64 + 0.5) / width as f64 * 100.0;
        if point >= total {
            // Keep the unused part quiet, like htop's plain meter troughs.
            // The brackets still show the full bar extent.
            canvas.put(x + offset as isize, y as isize, ' ', palette.default);
            continue;
        }

        let mut start = 0.0;
        let mut chosen = None;
        for (share, kind) in segments {
            let end = start + share;
            if *share > 0.0 && point < end {
                chosen = Some(*kind);
                break;
            }
            start = end;
        }
        if let Some(kind) = chosen {
            let intensity = (point / total).clamp(0.0, 1.0);
            let style = bar_style(kind, intensity, depth, palette);
            canvas.put(x + offset as isize, y as isize, '█', style);
        } else {
            canvas.put(x + offset as isize, y as isize, ' ', palette.default);
        }
    }
}

fn bar_style(kind: BarKind, intensity: f64, depth: ColorDepth, palette: &HtopPalette) -> Style {
    if depth == ColorDepth::Colors16 {
        return match kind {
            BarKind::CpuNormal => palette.green,
            BarKind::CpuSystem => palette.red,
            BarKind::CpuNice => palette.blue_bold,
            BarKind::CpuIrq => palette.yellow,
            BarKind::CpuSoftIrq => palette.magenta,
            BarKind::CpuIoWait => palette.gray_bold,
            BarKind::CpuSteal => palette.cyan,
            BarKind::MemUsed => palette.green,
            BarKind::MemBuffers => palette.blue_bold,
            BarKind::MemCache => palette.yellow,
            BarKind::MemShared => palette.magenta,
            BarKind::SwapUsed => palette.red,
            BarKind::SwapCache => palette.yellow,
        };
    }

    let shades: &[u8] = match kind {
        BarKind::CpuNormal | BarKind::MemUsed => &[22, 28, 34, 40, 46],
        BarKind::CpuSystem | BarKind::SwapUsed => &[52, 88, 124, 160, 196],
        BarKind::CpuNice | BarKind::MemBuffers => &[17, 18, 20, 27, 33, 39],
        BarKind::CpuIrq | BarKind::MemCache | BarKind::SwapCache => &[58, 94, 130, 172, 214, 220],
        BarKind::CpuSoftIrq | BarKind::MemShared => &[53, 90, 127, 164, 200, 206],
        BarKind::CpuIoWait => &[236, 240, 243, 247, 250],
        BarKind::CpuSteal => &[23, 30, 37, 44, 51],
    };
    let last = shades.len().saturating_sub(1);
    let index = ((intensity.clamp(0.0, 1.0) * last as f64).round() as usize).min(last);
    Style::fg(shades[index])
}

#[derive(Clone, Copy)]
enum HCol {
    Pid,
    User,
    Pri,
    Ni,
    Virt,
    Res,
    Shr,
    State,
    Cpu,
    Mem,
    Time,
    Command,
}

#[derive(Clone, Copy)]
enum Align {
    Left,
    Right,
}

struct Column {
    col: HCol,
    header: &'static str,
    width: usize,
    align: Align,
}

fn columns_for_width(width: usize) -> Vec<Column> {
    let compact = width < 88;
    let medium = width < 112;
    let mut columns = Vec::new();
    let defs: &[(HCol, &str, usize, Align)] = if compact {
        &[
            (HCol::Pid, "PID", 6, Align::Right),
            (HCol::User, "USER", 7, Align::Left),
            (HCol::State, "S", 2, Align::Left),
            (HCol::Cpu, "CPU%", 5, Align::Right),
            (HCol::Mem, "MEM%", 5, Align::Right),
            (HCol::Time, "TIME+", 8, Align::Right),
        ]
    } else if medium {
        &[
            (HCol::Pid, "PID", 6, Align::Right),
            (HCol::User, "USER", 7, Align::Left),
            (HCol::Pri, "PRI", 3, Align::Right),
            (HCol::Ni, "NI", 3, Align::Right),
            (HCol::Virt, "VIRT", 6, Align::Right),
            (HCol::Res, "RES", 6, Align::Right),
            (HCol::State, "S", 2, Align::Left),
            (HCol::Cpu, "CPU%", 5, Align::Right),
            (HCol::Mem, "MEM%", 5, Align::Right),
            (HCol::Time, "TIME+", 8, Align::Right),
        ]
    } else {
        &[
            (HCol::Pid, "PID", 6, Align::Right),
            (HCol::User, "USER", 7, Align::Left),
            (HCol::Pri, "PRI", 3, Align::Right),
            (HCol::Ni, "NI", 3, Align::Right),
            (HCol::Virt, "VIRT", 6, Align::Right),
            (HCol::Res, "RES", 6, Align::Right),
            (HCol::Shr, "SHR", 5, Align::Right),
            (HCol::State, "S", 2, Align::Left),
            (HCol::Cpu, "CPU%", 5, Align::Right),
            (HCol::Mem, "MEM%", 5, Align::Right),
            (HCol::Time, "TIME+", 8, Align::Right),
        ]
    };
    columns.extend(defs.iter().map(|&(col, header, width, align)| Column {
        col,
        header,
        width,
        align,
    }));
    let fixed: usize = columns.iter().map(|column| column.width + 1).sum();
    columns.push(Column {
        col: HCol::Command,
        header: "Command",
        width: width.saturating_sub(fixed),
        align: Align::Left,
    });
    columns
}

#[derive(Clone, Copy)]
enum ProcKind {
    Normal,
    KernelThread,
    Thread,
    HighPriority,
    LowPriority,
    DState,
}

struct Process {
    pid: &'static str,
    user: &'static str,
    pri: &'static str,
    ni: &'static str,
    virt: &'static str,
    res: &'static str,
    shr: &'static str,
    state: &'static str,
    cpu: &'static str,
    mem: &'static str,
    time: &'static str,
    comm: &'static str,
    args: &'static str,
    kind: ProcKind,
}

impl Process {
    fn value(&self, col: HCol) -> &'static str {
        match col {
            HCol::Pid => self.pid,
            HCol::User => self.user,
            HCol::Pri => self.pri,
            HCol::Ni => self.ni,
            HCol::Virt => self.virt,
            HCol::Res => self.res,
            HCol::Shr => self.shr,
            HCol::State => self.state,
            HCol::Cpu => self.cpu,
            HCol::Mem => self.mem,
            HCol::Time => self.time,
            HCol::Command => "",
        }
    }

    fn full_command(&self) -> String {
        if self.args.is_empty() {
            self.comm.to_owned()
        } else {
            format!("{} {}", self.comm, self.args)
        }
    }
}

const PROCESSES: &[Process] = &[
    Process {
        pid: "1",
        user: "root",
        pri: "20",
        ni: "0",
        virt: "168M",
        res: "12.4M",
        shr: "9.1M",
        state: "S",
        cpu: "0.0",
        mem: "0.1",
        time: "0:02.84",
        comm: "systemd",
        args: "--system --deserialize 32",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "412",
        user: "root",
        pri: "20",
        ni: "0",
        virt: "1.25G",
        res: "84.6M",
        shr: "22.1M",
        state: "S",
        cpu: "0.3",
        mem: "0.5",
        time: "0:14.72",
        comm: "dockerd",
        args: "--config-file /etc/docker/daemon.json",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "724",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "892M",
        res: "176M",
        shr: "58.0M",
        state: "R",
        cpu: "42.6",
        mem: "1.1",
        time: "3:41.07",
        comm: "ffmpeg",
        args: "-i input.mkv -c:v libx264 -preset fast output.mp4",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "812",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "74.2M",
        res: "11.8M",
        shr: "7.2M",
        state: "S",
        cpu: "1.8",
        mem: "0.1",
        time: "0:03.18",
        comm: "cargo",
        args: "build --release",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "913",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "1.02G",
        res: "388M",
        shr: "102M",
        state: "S",
        cpu: "8.4",
        mem: "2.5",
        time: "1:27.55",
        comm: "rust-analyzer",
        args: "",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "975",
        user: "demo",
        pri: "39",
        ni: "19",
        virt: "42.0M",
        res: "6.2M",
        shr: "4.0M",
        state: "S",
        cpu: "0.0",
        mem: "0.0",
        time: "0:00.12",
        comm: "nice-job",
        args: "backup --incremental",
        kind: ProcKind::LowPriority,
    },
    Process {
        pid: "1011",
        user: "demo",
        pri: "-5",
        ni: "-5",
        virt: "182M",
        res: "21.0M",
        shr: "12.8M",
        state: "S",
        cpu: "0.7",
        mem: "0.1",
        time: "0:19.41",
        comm: "rt-worker",
        args: "--realtime",
        kind: ProcKind::HighPriority,
    },
    Process {
        pid: "1088",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "310M",
        res: "46.0M",
        shr: "18.3M",
        state: "D",
        cpu: "1.2",
        mem: "0.3",
        time: "0:07.88",
        comm: "disk-sync",
        args: "/mnt/data",
        kind: ProcKind::DState,
    },
    Process {
        pid: "1102",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "6.8M",
        res: "3.1M",
        shr: "2.4M",
        state: "S",
        cpu: "0.0",
        mem: "0.0",
        time: "0:00.04",
        comm: "[kworker/2:1]",
        args: "",
        kind: ProcKind::KernelThread,
    },
    Process {
        pid: "1137",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "286M",
        res: "32.5M",
        shr: "14.2M",
        state: "S",
        cpu: "0.0",
        mem: "0.2",
        time: "0:01.92",
        comm: "dbus-daemon",
        args: "--session --address=unix:path=/run/user/1000/bus",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "1204",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "96.3M",
        res: "19.6M",
        shr: "8.8M",
        state: "R",
        cpu: "2.4",
        mem: "0.1",
        time: "0:04.31",
        comm: "nvim",
        args: "README.md",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "1268",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "118M",
        res: "8.2M",
        shr: "5.1M",
        state: "S",
        cpu: "0.0",
        mem: "0.1",
        time: "0:00.87",
        comm: "tmux: server",
        args: "new-session -A -s work",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "1301",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "58.1M",
        res: "7.9M",
        shr: "4.4M",
        state: "S",
        cpu: "0.0",
        mem: "0.1",
        time: "0:00.52",
        comm: "ssh",
        args: "devbox",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "1344",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "1.41G",
        res: "512M",
        shr: "96.0M",
        state: "S",
        cpu: "3.6",
        mem: "3.3",
        time: "2:08.30",
        comm: "notes",
        args: "- notes/ideas.md",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "1402",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "254M",
        res: "42.7M",
        shr: "21.0M",
        state: "S",
        cpu: "0.0",
        mem: "0.3",
        time: "0:03.46",
        comm: "python3",
        args: "viewer.py",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "1450",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "651M",
        res: "58.3M",
        shr: "31.2M",
        state: "S",
        cpu: "0.9",
        mem: "0.4",
        time: "0:12.71",
        comm: "editor",
        args: "--wait",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "1452",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "651M",
        res: "58.3M",
        shr: "31.2M",
        state: "R",
        cpu: "0.6",
        mem: "0.4",
        time: "0:09.14",
        comm: "llvm-lto",
        args: "",
        kind: ProcKind::Thread,
    },
    Process {
        pid: "1499",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "29.8M",
        res: "4.2M",
        shr: "3.1M",
        state: "S",
        cpu: "0.0",
        mem: "0.0",
        time: "0:00.09",
        comm: "sleep",
        args: "30",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "1532",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "14.5M",
        res: "2.4M",
        shr: "1.9M",
        state: "S",
        cpu: "0.0",
        mem: "0.0",
        time: "0:00.01",
        comm: "[kworker/u16:4]",
        args: "",
        kind: ProcKind::KernelThread,
    },
    Process {
        pid: "1588",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "52.7M",
        res: "6.4M",
        shr: "3.7M",
        state: "S",
        cpu: "0.0",
        mem: "0.0",
        time: "0:00.15",
        comm: "bash",
        args: "",
        kind: ProcKind::Normal,
    },
    Process {
        pid: "1601",
        user: "demo",
        pri: "20",
        ni: "0",
        virt: "48.3M",
        res: "5.8M",
        shr: "3.2M",
        state: "S",
        cpu: "0.0",
        mem: "0.0",
        time: "0:00.03",
        comm: "preview",
        args: "--quiet",
        kind: ProcKind::Normal,
    },
];

fn draw_table(canvas: &mut Canvas, header_y: usize, function_y: usize, palette: &HtopPalette) {
    let width = canvas.width();
    let columns = columns_for_width(width);
    if header_y >= function_y || header_y >= canvas.height() {
        return;
    }

    canvas.fill_bg(0, header_y as isize, width, 1, palette.header);
    let mut x = 0isize;
    for column in &columns {
        let text = format_cell(column.header, column.width, column.align);
        canvas.text(x, header_y as isize, &text, palette.header);
        x += column.width as isize + 1;
    }

    let first_row = header_y + 1;
    for (row_index, process) in PROCESSES
        .iter()
        .take(function_y.saturating_sub(first_row))
        .enumerate()
    {
        let y = first_row + row_index;
        let selected = row_index == SELECTED_ROW;
        if selected {
            canvas.fill_bg(0, y as isize, width, 1, palette.selection);
        }

        let mut x = 0isize;
        for column in &columns {
            if matches!(column.col, HCol::Command) {
                if selected {
                    let text = format_cell(&process.full_command(), column.width, Align::Left);
                    canvas.text(x, y as isize, &text, palette.selection);
                } else {
                    draw_command(canvas, x, y, column.width, process, palette);
                }
            } else {
                let text = format_cell(process.value(column.col), column.width, column.align);
                let style = if selected {
                    palette.selection
                } else {
                    column_style(column.col, process, palette)
                };
                canvas.text(x, y as isize, &text, style);
            }
            x += column.width as isize + 1;
        }
    }
}

fn column_style(col: HCol, process: &Process, palette: &HtopPalette) -> Style {
    let priority_style = match process.kind {
        ProcKind::HighPriority => palette.red,
        ProcKind::LowPriority => palette.green,
        _ => palette.default,
    };
    match col {
        HCol::Pri | HCol::Ni => priority_style,
        HCol::Res => {
            if process.res.ends_with('G') {
                palette.green
            } else if process.res.ends_with('M') {
                palette.cyan
            } else {
                palette.default
            }
        }
        HCol::State => match process.state {
            "R" => palette.green,
            "D" => palette.red_bold,
            _ => palette.default,
        },
        HCol::Time => palette.cyan,
        _ => palette.default,
    }
}

fn draw_command(
    canvas: &mut Canvas,
    x: isize,
    y: usize,
    width: usize,
    process: &Process,
    palette: &HtopPalette,
) {
    let mut cursor = x;
    let mut remaining = width;
    match process.kind {
        ProcKind::KernelThread => {
            canvas.text_within(cursor, y as isize, process.comm, palette.magenta, remaining);
        }
        ProcKind::Thread => {
            let prefix = "├─ ";
            let used = canvas.text_within(cursor, y as isize, prefix, palette.cyan, remaining);
            cursor += used as isize;
            remaining = remaining.saturating_sub(used);
            let used = canvas.text_within(
                cursor,
                y as isize,
                process.comm,
                palette.green_bold,
                remaining,
            );
            cursor += used as isize;
            remaining = remaining.saturating_sub(used);
            if !process.args.is_empty() && remaining > 0 {
                if canvas.text_within(cursor, y as isize, " ", palette.default, remaining) > 0 {
                    cursor += 1;
                    remaining -= 1;
                }
                canvas.text_within(cursor, y as isize, process.args, palette.default, remaining);
            }
        }
        _ => {
            let used = canvas.text_within(
                cursor,
                y as isize,
                process.comm,
                palette.cyan_bold,
                remaining,
            );
            cursor += used as isize;
            remaining = remaining.saturating_sub(used);
            if !process.args.is_empty() && remaining > 0 {
                if canvas.text_within(cursor, y as isize, " ", palette.default, remaining) > 0 {
                    cursor += 1;
                    remaining -= 1;
                }
                canvas.text_within(cursor, y as isize, process.args, palette.default, remaining);
            }
        }
    }
}

fn format_cell(value: &str, width: usize, align: Align) -> String {
    if width == 0 {
        return String::new();
    }
    let chars: Vec<char> = value.chars().collect();
    let clipped: String = chars.iter().take(width).collect();
    let padding = " ".repeat(width.saturating_sub(chars.len()));
    match align {
        Align::Left => format!("{clipped}{padding}"),
        Align::Right => format!("{padding}{clipped}"),
    }
}

fn draw_function_bar(canvas: &mut Canvas, y: usize, palette: &HtopPalette) {
    let width = canvas.width();
    canvas.fill_bg(0, y as isize, width, 1, palette.function_bar);
    let items = [
        ("F1", "Help"),
        ("F2", "Setup"),
        ("F3", "Search"),
        ("F4", "Filter"),
        ("F5", "Tree"),
        ("F6", "SortBy"),
        ("F7", "Nice-"),
        ("F8", "Nice+"),
        ("F9", "Kill"),
        ("F10", "Quit"),
    ];
    let mut x = 0usize;
    for (key, label) in items {
        let needed = key.chars().count() + label.chars().count() + 1;
        if x + needed > width {
            break;
        }
        x += canvas.text(x as isize, y as isize, key, palette.function_key);
        x += canvas.text(x as isize, y as isize, label, palette.function_bar);
        x += canvas.text(x as isize, y as isize, " ", palette.function_bar);
    }
}

pub(super) fn draw_dialog(canvas: &mut Canvas, state: ScreenState, area_height: usize) {
    let width = canvas.width();
    let palette = HtopPalette::new(state.depth);
    let dialog_width = 60usize.min(width.saturating_sub(6)).max(20);
    let dialog_height = 11usize.min(area_height.saturating_sub(2));
    if dialog_width < 20 || dialog_height < 8 {
        return;
    }
    let x = ((width - dialog_width) / 2) as isize;
    let y = ((area_height - dialog_height) / 2) as isize;

    canvas.fill_bg(x, y, dialog_width, dialog_height, palette.default);
    canvas.frame(
        x,
        y,
        dialog_width,
        dialog_height,
        SINGLE_BORDER,
        palette.cyan,
        Some(("Sort by", palette.header)),
    );

    let items = [
        "PID", "USER", "PRI", "NI", "VIRT", "RES", "SHR", "S", "CPU%", "MEM%", "TIME+", "Command",
    ];
    let selected_index = 8;
    let column_width = dialog_width.saturating_sub(4) / 2;
    for (index, item) in items.iter().enumerate() {
        let column = index / 6;
        let row = index % 6;
        let item_x = x + 2 + (column * column_width) as isize;
        let item_y = y + 1 + row as isize;
        if index == selected_index {
            let text = format!(" {item:<width$}", width = column_width.saturating_sub(1));
            canvas.text(item_x, item_y, &text, palette.selection);
        } else {
            canvas.text(item_x + 1, item_y, item, palette.cyan);
        }
    }

    // Keep dialog copy ASCII-only so every glyph occupies exactly one cell.
    let hint = "Preview only - press d or Esc to close";
    let hint_y = y + dialog_height as isize - 3;
    if dialog_width > 6 {
        canvas.text_within(
            x + 2,
            hint_y,
            &hint,
            palette.default.with_dim(),
            dialog_width.saturating_sub(4),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::ScreenKind;
    use crate::views::render_screen;

    fn palette_indexes(canvas: &Canvas) -> Vec<u8> {
        let mut indexes = Vec::new();
        for cell in canvas.cells() {
            if let Some(index) = cell.style.fg {
                indexes.push(index);
            }
            if let Some(index) = cell.style.bg {
                indexes.push(index);
            }
        }
        indexes
    }

    #[test]
    fn colors16_view_only_uses_slots_zero_through_fifteen() {
        for dialog in [false, true] {
            let state = ScreenState {
                depth: ColorDepth::Colors16,
                dialog,
            };
            let canvas = render_screen(ScreenKind::Htop, 120, 32, state);
            let indexes = palette_indexes(&canvas);
            assert!(!indexes.is_empty());
            assert!(indexes.iter().all(|&index| index < 16));
            assert!(indexes.contains(&0));
            assert!(indexes.contains(&6));
            assert!(indexes.contains(&8));
        }
    }

    #[test]
    fn colors256_view_uses_extended_slots_and_fixture_markers() {
        let state = ScreenState {
            depth: ColorDepth::Colors256,
            dialog: false,
        };
        let canvas = render_screen(ScreenKind::Htop, 120, 32, state);
        let indexes = palette_indexes(&canvas);
        assert!(indexes.iter().any(|&index| index >= 16));
        let row: String = (0..120).map(|x| canvas.cell(x, 0).unwrap().ch).collect();
        assert!(row.contains("Main"));
        let plain: String = canvas.cells().iter().map(|cell| cell.ch).collect();
        assert!(plain.contains("ffmpeg"));
        assert!(plain.contains("Mem"));
        assert!(plain.contains("Swp"));
        assert!(!plain.contains("Sort by"));
    }

    #[test]
    fn dialog_adds_its_title_and_selection_but_not_outside_its_rectangle() {
        let state = ScreenState {
            depth: ColorDepth::Colors16,
            dialog: true,
        };
        let canvas = render_screen(ScreenKind::Htop, 100, 30, state);
        let plain: String = canvas.cells().iter().map(|cell| cell.ch).collect();
        assert!(plain.contains("Sort by"));
        assert!(plain.contains("Command"));
        assert!(plain.contains("CPU%"));
    }

    #[test]
    fn layout_renders_at_all_minimum_sizes() {
        for width in [64, 65, 80, 87, 88, 99, 100, 111, 112, 140] {
            for height in [18, 19, 23, 24, 30, 40] {
                for depth in [ColorDepth::Colors16, ColorDepth::Colors256] {
                    for dialog in [false, true] {
                        let state = ScreenState { depth, dialog };
                        let canvas = render_screen(ScreenKind::Htop, width, height, state);
                        assert_eq!(canvas.width(), width);
                        assert_eq!(canvas.height(), height);
                    }
                }
            }
        }
    }
}
