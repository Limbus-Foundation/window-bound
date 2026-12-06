
<img width="100%" alt="window-bound-banner" src="https://github.com/user-attachments/assets/eda94421-5247-4e1a-a14f-c7f04a2cb3d6" />

# Window Bound

Read and control Windows windows from Node.js.

`@limbusfoundation/window-bound` provides a TypeScript API for listing windows, reading their position, size and state, and moving, resizing, maximizing, minimizing, restoring, focusing and closing them through native Win32 APIs.

The native implementation is written in Rust and communicates with Windows through N-API.

> **Windows only**

---

## Installation

```bash
npm install @limbusfoundation/window-bound
```

---

## Basic Usage

```ts
import { WindowBound } from "@limbusfoundation/window-bound";

const windows = new WindowBound();

// Window currently in the foreground
const active = windows.getWindow();

if(active) {
	console.log(active.title, active.x, active.y, active.width, active.height);

	windows.setPosition(active.handle, 100, 100);
	windows.setSize(active.handle, 900, 600);
};
```

A ready-to-use instance is also exported:

```ts
import { windowBound } from "@limbusfoundation/window-bound";

windowBound.getAllWindows().forEach(window => console.log(window.title));
```

---

# Window Handles

Every window is identified by a numeric `handle` (the Windows `HWND`).

You can get handles from `getWindow()` and `getAllWindows()`, then pass them to the other methods.

```ts
const [first] = windows.getAllWindows();

windows.minimize(first.handle);
```

Handles are only valid while the window exists. Passing a handle that does not belong to an existing window throws an error, except for `getWindow()`, which returns `null`.

---

# Reading Windows

## `getWindow(handle?)`

Get information about a window.

```ts
const active = windows.getWindow();        // foreground window
const other = windows.getWindow(123456);   // specific window
```

Returns `null` when the window does not exist or when there is no foreground window.

## `getAllWindows(includeHidden?)`

List windows.

```ts
const visible = windows.getAllWindows();
const everything = windows.getAllWindows(true);
```

By default only real application windows are listed. A window is listed when it:

- is visible;
- has a title;
- is not cloaked by Windows (suspended UWP apps and windows on other virtual desktops);
- is not the desktop (`Program Manager`).

Pass `true` to list every top-level window, including hidden ones.

## WindowInfo

```ts
interface WindowInfo {
	handle: number;
	title: string;
	className: string;
	processId: number;
	executablePath?: string;
	x: number;
	y: number;
	width: number;
	height: number;
	state: WindowState;
	visible: boolean;
	focused: boolean;
}
```

| Property | Description |
|---|---|
| `handle` | Window handle (`HWND`) |
| `title` | Window title |
| `className` | Win32 window class name |
| `processId` | Id of the process that owns the window |
| `executablePath` | Full path of the process executable, such as `C:\Program Files\...\Code.exe`. `undefined` when Windows denies access to the process |
| `x`, `y` | Position of the window's top-left corner |
| `width`, `height` | Window size |
| `state` | Window state |
| `visible` | Whether the window is visible |
| `focused` | Whether it is the foreground window |

---

# Position and Size

## `getPosition(handle)`

```ts
const { x, y } = windows.getPosition(handle);
```

## `setPosition(handle, x, y)`

Move a window without changing its size or stacking order.

```ts
windows.setPosition(handle, 100, 100);
```

## `getSize(handle)`

```ts
const { width, height } = windows.getSize(handle);
```

## `setSize(handle, width, height)`

Resize a window without moving it. Negative values throw an error.

```ts
windows.setSize(handle, 900, 600);
```

## Visible Bounds

Position and size describe the **visible** window, without the invisible resize border and shadow that Windows 10/11 adds around windows. A maximized window on a 1600x900 screen reports `0, 0` instead of `-8, -8`, and `setPosition(handle, 0, 0)` places the visible edge at the corner of the screen.

## Minimized Windows

A minimized window reports and accepts its **restored** position and size, not the off-screen coordinates Windows uses while minimized.

```ts
windows.minimize(handle);

windows.getPosition(handle);          // position it will have when restored
windows.setSize(handle, 800, 600);    // takes effect when the window is restored
```

The invisible border of a minimized window cannot be measured, so it is taken from the last time the window was seen in its normal state. A window that was already minimized the first time it was read may report values a few pixels off until it has been restored once.

---

# State

## `getState(handle)`

```ts
type WindowState = "normal" | "maximized" | "minimized";

const state = windows.getState(handle);
```

## `maximize(handle)`

```ts
windows.maximize(handle);
```

## `minimize(handle)`

```ts
windows.minimize(handle);
```

## `restore(handle)`

Restore a maximized or minimized window to its normal state.

```ts
windows.restore(handle);
```

---

# Focus and Closing

## `focus(handle)`

Bring a window to the foreground. A minimized window is restored first.

```ts
const focused = windows.focus(handle);
```

Returns `false` when Windows refused to give focus to the window. This can happen, for example, with windows from elevated processes when your application is not elevated.

## `close(handle)`

Ask a window to close.

```ts
windows.close(handle);
```

`close()` sends a `WM_CLOSE` message, the same request sent when the user clicks the close button. The application can still ask the user to save changes or refuse to close. It does not terminate the process.

---

# Safe Usage

`close()`, `setPosition()` and `setSize()` act on real windows of other applications.

- Do not call `close()` on handles you did not pick on purpose. The window you are running in (your terminal, for example) is also a valid target.
- Windows can be closed between listing them and acting on them. Wrap calls in `try` / `catch` when a handle may be stale.

```ts
try {
	windows.restore(handle);
} catch(error) {
	console.log("Window no longer exists");
};
```

---

# Complete Example

```ts
import { WindowBound } from "@limbusfoundation/window-bound";

const windows = new WindowBound();

const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));

const main = async () => {
	const target = windows.getWindow();

	if(!target) {
		return;
	};

	const handle = target.handle;
	const original = { position: windows.getPosition(handle), size: windows.getSize(handle), state: windows.getState(handle) };

	windows.setPosition(handle, 100, 100);
	windows.setSize(handle, 900, 600);
	await sleep(1000);

	windows.maximize(handle);
	await sleep(1000);

	windows.minimize(handle);
	await sleep(1000);

	windows.focus(handle);
	await sleep(1000);

	windows.setPosition(handle, original.position.x, original.position.y);
	windows.setSize(handle, original.size.width, original.size.height);

	if(original.state === "maximized") {
		windows.maximize(handle);
	};
};

main();
```

---

# API Reference

## Reading

| Method | Description |
|---|---|
| `getWindow(handle?)` | Get a window, or the foreground window when no handle is given |
| `getAllWindows(includeHidden?)` | List windows |

## Position and Size

| Method | Description |
|---|---|
| `getPosition(handle)` | Get the window position |
| `setPosition(handle, x, y)` | Move the window |
| `getSize(handle)` | Get the window size |
| `setSize(handle, width, height)` | Resize the window |

## State

| Method | Description |
|---|---|
| `getState(handle)` | Get `"normal"`, `"maximized"` or `"minimized"` |
| `maximize(handle)` | Maximize the window |
| `minimize(handle)` | Minimize the window |
| `restore(handle)` | Restore the window |

## Focus and Closing

| Method | Description |
|---|---|
| `focus(handle)` | Bring the window to the foreground |
| `close(handle)` | Ask the window to close |

## Types and Constants

| Export | Description |
|---|---|
| `WindowBound` | Main window controller |
| `windowBound` | Ready-to-use `WindowBound` instance |
| `WindowInfo` | Window information interface |
| `WindowPosition` | Position interface (`x`, `y`) |
| `WindowSize` | Size interface (`width`, `height`) |
| `WindowState` | Window state type |

---

# Native Implementation

Window Bound uses a native architecture:

```text
TypeScript
    ↓
N-API
    ↓
Rust
    ↓
Win32
    ↓
Windows
```

Windows are enumerated with `EnumWindows` and inspected with the Win32 window APIs. Visible bounds come from the Desktop Window Manager (`DWMWA_EXTENDED_FRAME_BOUNDS`), and cloaked windows are detected with `DWMWA_CLOAKED`.

---

**Built with Rust. Exposed through TypeScript. Powered by Win32.**
