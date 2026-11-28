// A sheet's `navigationDetent` words as UIKit keeps them (SheetDetentsIOS.swift `keptDetents`): ascending, point
// heights before shares, `large` last; a word it cannot read, and one out of order, are dropped.
const TALLEST = "(100% - env(safe-area-inset-top, 0px) - 12px - env(safe-area-inset-bottom, 0px))";
export function keptDetents(said) {
  const kept = [];
  for (const word of said.split(" ").filter(Boolean)) {
    const share = word.endsWith("%") ? Number(word.slice(0, -1)) : NaN, points = Number(word);
    const [kind, height] = word === "large" ? ["large", 100] : word === "medium" ? ["share", 50] : word === "fit-content" ? ["content", 0]
      : word.endsWith("%") ? share > 0 && share <= 100 ? share === 100 ? ["large", 100] : ["share", share] : []
      : Number.isFinite(points) && points > 0 ? ["points", points] : [];
    const last = kept.at(-1);
    const ascends = last && (last.kind === kind ? height > last.height : last.kind === "points" && kind === "share");
    if (kind && (!last || last.kind !== "large" && (kind === "large" ? !(last.kind === "content" && kept.length > 1) : kind === "content" ? last.kind !== "content" : ascends))) kept.push({ word, kind, height });
  }
  return kept;
}
// The CSS height of the kept detent at `at` ("" for `large` and `fit-content`). A point height before a share is no
// taller than that share, where iOS leaves it out on a screen too short for it.
export function detentHeight(kept, at) {
  const shareOf = (d) => `calc(${TALLEST} * ${d.word === "medium" ? ".5" : d.height / 100})`;
  const d = kept[at], above = kept.slice(at + 1).find((k) => k.kind === "share");
  return d?.kind === "share" ? shareOf(d) : d?.kind === "points" ? above ? `min(${d.height}px, ${shareOf(above)})` : `${d.height}px` : "";
}
// The route hears the word its sheet rests at as `detentchange`, each time that word changes (the web sheet does not
// move between detents, so only its presentation and new detents change it). After the projection that chose it, so
// its action runs on a settled page.
export function hearDetent(route, word) {
  if (route.$detentHeard === word) return;
  route.$detentHeard = word;
  queueMicrotask(() => route.isConnected && route.dispatchEvent(new CustomEvent("exactdetentchange", { detail: word })));
}
