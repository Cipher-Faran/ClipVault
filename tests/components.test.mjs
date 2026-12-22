import { after, test } from "node:test";
import assert from "node:assert/strict";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer } from "vite";

const server = await createServer({
  configFile: false,
  server: { middlewareMode: true, hmr: false, watch: null },
  optimizeDeps: { noDiscovery: true },
});
after(() => server.close());
const { ClipCard } = await server.ssrLoadModule("/src/components/ClipCard.tsx");
const { QuickPopup } = await server.ssrLoadModule("/src/components/QuickPopup.tsx");
const { QrModal } = await server.ssrLoadModule("/src/components/QrModal.tsx");
const render = (component, props) => renderToStaticMarkup(createElement(component, props));
const clip = { id: 1, content: "sample password", clip_type:"text", category:"text",
  tags: [], metadata: JSON.stringify({ source_app:"Example editor" }) };

test("Show the source and QR action on a text card", () => {
  const view = render(ClipCard,{clip});
  assert.match(view,/Example editor/);
  assert.match(view,/Share QR/);
});
test("Locked vault items hide their content and QR button", () => {
  const view = render(ClipCard,{clip:{...clip,is_vault:true},isVaultUnlocked:false});
  assert.doesNotMatch(view,/sample password|Share QR/);
});
test("Show the selection rank in merge mode", () => {
  const view = render(ClipCard,{clip,pick:{rank:2}});
  assert.match(view,/aria-label="Select text clip" aria-pressed="true">2/);
});
test("The create dialog offers a pinned snippet", () => {
  assert.match(render(QuickPopup,{mode:"create"}),/Pin as quick snippet/);
});
test("QR offers Wi-Fi and hides the vault password caption", () => {
  const view = render(QrModal,{clip:{...clip,is_vault:true}});
  assert.match(view,/Wi-Fi password/);
  assert.match(view,/viewBox="0 0 [0-9]+ [0-9]+"/);
  assert.doesNotMatch(view,/sample password/);
});
test("Image sharing waits for confirmation", () => {
  const view = render(QrModal,{clip:{...clip,clip_type:"image"}});
  assert.match(view,/Share for 2 minutes/);
  assert.doesNotMatch(view,/Wi-Fi password/);
});
