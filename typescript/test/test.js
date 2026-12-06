
// WINDOW-BOUND [TEST] :

import { WindowBound } from "../dist/window-bound.js";

const windowBound = new WindowBound();

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

const show = (label, handle) => console.log(label, windowBound.getState(handle), windowBound.getPosition(handle), windowBound.getSize(handle));

const main = async () => {
    
	const target = windowBound.getWindow();

	if (!target) {
		console.log("[ERROR] no window in focus");
		return;
	}

	const handle = target.handle;

	console.log("[TARGET]", handle, target.title, target.className, "pid:", target.processId);

	const all = windowBound.getAllWindows();

	console.log("[GET ALL WINDOWS] ", all);
	console.log("[GET ALL WINDOWS] visibles :", all.length);
	console.table(all.map(window => ({ handle: window.handle, title: window.title.slice(0, 40), state: window.state, x: window.x, y: window.y, width: window.width, height: window.height, focused: window.focused })));
	console.log("[GET ALL WINDOWS] hided included:", windowBound.getAllWindows(true).length);

	console.log("[GET WINDOW 999999] ->", windowBound.getWindow(999999));

	try {
		windowBound.getPosition(999999);
	} catch (error) {
		console.log("[GET POSITION 999999] error waited:", error.message);
	}

	const original = { state: windowBound.getState(handle), position: windowBound.getPosition(handle), size: windowBound.getSize(handle) };

	console.log("[ORIGINAL]", original);

	if (original.state !== "normal") {
		windowBound.restore(handle);
		await sleep(600);
	}

	const base = { position: windowBound.getPosition(handle), size: windowBound.getSize(handle) };

	console.log("[SET POSITION] +100,+100");
	windowBound.setPosition(handle, base.position.x + 100, base.position.y + 100);
	await sleep(800);
	show("  ->", handle);

	console.log("[SET SIZE] 900x600");
	windowBound.setSize(handle, 900, 600);
	await sleep(800);
	show("  ->", handle);

	console.log("[MAXIMIZE]");
	windowBound.maximize(handle);
	await sleep(800);
	show("  ->", handle);

	console.log("[RESTORE]");
	windowBound.restore(handle);
	await sleep(800);
	show("  ->", handle);

	console.log("[MINIMIZE]");
	windowBound.minimize(handle);
	await sleep(800);
	show("  ->", handle);

	console.log("[SET POSITION/SIZE MINIMIZED]");
	windowBound.setPosition(handle, base.position.x, base.position.y);
	windowBound.setSize(handle, base.size.width, base.size.height);
	show("  ->", handle);

	console.log("[FOCUS]");
	const focused = windowBound.focus(handle);
	await sleep(800);
	console.log("  -> FOCUS RETURN :", focused, "| IN FOCUS :", windowBound.getWindow()?.handle === handle);
	show("  ->", handle);

	console.log("[RESTORE THE ORIGINAL STATE]");
	windowBound.setPosition(handle, original.position.x, original.position.y);
	windowBound.setSize(handle, original.size.width, original.size.height);

	if (original.state === "maximized") {
		windowBound.maximize(handle);
	} else if (original.state === "minimized") {
		windowBound.minimize(handle);
	}

	await sleep(500);
	show("  ->", handle);

	console.log("[END]");
};

main().catch(error => console.error("[ERROR]", error));