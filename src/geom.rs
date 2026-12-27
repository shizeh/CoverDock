//! Calculs de position, en pixels physiques. Aucun appel à Windows ici.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn right(&self) -> i32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> i32 {
        self.y + self.h
    }
}

fn clamp(v: i32, lo: i32, hi: i32) -> i32 {
    v.min(hi).max(lo)
}

/// Place du lecteur sur la barre. `right` est l'endroit voulu pour son bord droit, `widths` ses
/// largeurs possibles, de la préférée à la plus petite, et `busy` ce qui occupe déjà la barre.
/// Il prend l'espace libre le plus proche ; sans aucun espace, la plus petite largeur près de l'horloge.
pub fn place(taskbar: Rect, tray_left: i32, right: i32, widths: &[i32], busy: &[(i32, i32)], pad: i32) -> Rect {
    let end = tray_left.min(taskbar.right());
    let mut busy: Vec<_> = busy.iter().copied().filter(|&(a, b)| b > a && b > taskbar.x && a < end).collect();
    busy.sort_unstable();
    busy.push((end, end));
    let at = |x, w| Rect { x, y: taskbar.y, w, h: taskbar.h };
    for &w in widths {
        let (mut from, mut best) = (taskbar.x, None::<i32>);
        for &(a, b) in &busy {
            if a - from >= w + 2 * pad {
                let x = clamp(right - w, from + pad, a - pad - w);
                if best.is_none_or(|old| (x + w - right).abs() < (old + w - right).abs()) {
                    best = Some(x);
                }
            }
            from = from.max(b);
        }
        if let Some(x) = best {
            return at(x, w);
        }
    }
    let w = widths.last().copied().unwrap_or(0);
    at((end - w).max(taskbar.x), w)
}

/// Panneau centré sur le lecteur, au-dessus ou en dessous selon la barre, toujours dans l'écran.
pub fn panel_rect(bar: Rect, work: Rect, w: i32, h: i32, gap: i32) -> Rect {
    let w = w.min(work.w - 2 * gap);
    let h = h.min(work.h - 2 * gap);
    let x = clamp(bar.x + bar.w / 2 - w / 2, work.x + gap, work.right() - w - gap);
    let below = bar.y + bar.h / 2 < work.y + work.h / 2;
    let y = if below { work.y + gap } else { work.bottom() - h - gap };
    Rect { x, y, w, h }
}

/// Vrai si la fenêtre couvre tout l'écran (jeu, vidéo plein écran).
pub fn covers(win: Rect, screen: Rect) -> bool {
    win.x <= screen.x && win.y <= screen.y && win.right() >= screen.right() && win.bottom() >= screen.bottom()
}

#[cfg(test)]
mod tests {
    use super::*;
    const TB: Rect = Rect { x: 0, y: 1032, w: 1920, h: 48 };
    const WORK: Rect = Rect { x: 0, y: 0, w: 1920, h: 1032 };

    const W: [i32; 2] = [170, 40];

    #[test]
    fn bar_sits_left_of_the_clock() {
        assert_eq!(place(TB, 1700, 1692, &W, &[], 4), Rect { x: 1522, y: 1032, w: 170, h: 48 });
    }
    #[test]
    fn bar_never_covers_an_icon() {
        // Une icône juste là où il voulait se mettre : il se décale à côté.
        let r = place(TB, 1700, 1692, &W, &[(1540, 1584)], 4);
        assert_eq!((r.x, r.w), (1366, 170));
        // Plus proche à droite qu'à gauche.
        assert_eq!(place(TB, 1700, 1000, &W, &[(700, 900)], 4).x, 904);
    }
    #[test]
    fn bar_shrinks_when_there_is_little_room() {
        let r = place(TB, 1700, 1692, &W, &[(0, 1600)], 4);
        assert_eq!((r.x, r.w), (1652, 40));
        let full = place(TB, 1700, 1692, &W, &[(0, 1700)], 4);
        assert_eq!((full.x, full.w), (1660, 40));
    }
    #[test]
    fn bar_stays_on_the_taskbar() {
        assert_eq!(place(TB, 1700, -500, &W, &[], 4).x, 4);
        assert_eq!(place(TB, 1700, 9999, &W, &[], 4).right(), 1696);
        assert_eq!(place(TB, 1700, 800, &W, &[(1650, 1750), (-50, 20), (300, 300)], 4).x, 630);
    }
    #[test]
    fn panel_is_above_and_inside() {
        let p = panel_rect(Rect { x: 1600, y: 1032, w: 300, h: 48 }, WORK, 360, 640, 12);
        assert_eq!(p, Rect { x: 1548, y: 380, w: 360, h: 640 });
        let left = panel_rect(Rect { x: 0, y: 1032, w: 300, h: 48 }, WORK, 360, 640, 12);
        assert_eq!(left.x, 12);
    }
    #[test]
    fn panel_shrinks_on_a_small_screen() {
        let work = Rect { x: 0, y: 0, w: 1024, h: 560 };
        let p = panel_rect(Rect { x: 500, y: 560, w: 300, h: 40 }, work, 360, 640, 12);
        assert_eq!((p.y, p.h), (12, 536));
    }
    #[test]
    fn panel_goes_below_a_top_taskbar_and_onto_a_left_screen() {
        let work = Rect { x: -1920, y: 48, w: 1920, h: 1032 };
        let p = panel_rect(Rect { x: -600, y: 0, w: 300, h: 48 }, work, 360, 640, 12);
        assert_eq!((p.x, p.y), (-630, 60));
    }
    #[test]
    fn fullscreen() {
        let s = Rect { x: 0, y: 0, w: 1920, h: 1080 };
        assert!(covers(s, s));
        assert!(!covers(WORK, s));
    }
}
