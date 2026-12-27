import type { Locator } from "playwright";
import { OverlayKit } from "../typescript/overlaykit";

export async function explain(kit: OverlayKit, target: Locator, text: string) {
  const box = await target.boundingBox();
  if (!box) throw new Error("the element is not visible");
  const origin = await target.page().evaluate(() => {
    const side = (outerWidth - innerWidth) / 2;
    return { x: screenX - screen.availLeft + side, y: screenY - screen.availTop + outerHeight - innerHeight - side };
  });
  const area = { x: box.x + origin.x, y: box.y + origin.y, width: box.width, height: box.height };
  return kit.draw("callout", { target: area, text });
}
