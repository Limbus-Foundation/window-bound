// WINDOW BOUND : 
import { WindowBound as NativeWindowBound } from '../../index.js';
export class WindowBound {
    native = new NativeWindowBound();
    getPosition = (handle) => this.native.getPosition(handle);
    setPosition = (handle, x, y) => this.native.setPosition(handle, x, y);
    getSize = (handle) => this.native.getSize(handle);
    setSize = (handle, width, height) => this.native.setSize(handle, width, height);
    getWindow = (handle) => this.native.getWindow(handle);
    getAllWindows = (includeHidden) => this.native.getAllWindows(includeHidden);
    getState = (handle) => this.native.getState(handle);
    maximize = (handle) => this.native.maximize(handle);
    minimize = (handle) => this.native.minimize(handle);
    restore = (handle) => this.native.restore(handle);
    close = (handle) => this.native.close(handle);
    focus = (handle) => this.native.focus(handle);
}
export const windowBound = new WindowBound();
//# sourceMappingURL=window-bound.js.map