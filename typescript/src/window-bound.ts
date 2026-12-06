
// WINDOW BOUND : 

import { WindowBound as NativeWindowBound } from '../../index.js';

export type WindowState = 'normal' | 'maximized' | 'minimized';

export interface WindowPosition {
	x: number;
	y: number;
}

export interface WindowSize {
	width: number;
	height: number;
}

export interface WindowInfo {
	handle: number;
	title: string;
	className: string;
	processId: number;
	x: number;
	y: number;
	width: number;
	height: number;
	state: WindowState;
	visible: boolean;
	focused: boolean;
}

export class WindowBound {

	private native = new NativeWindowBound();

	public getPosition = (handle: number): WindowPosition => this.native.getPosition(handle);

	public setPosition = (handle: number, x: number, y: number): void => this.native.setPosition(handle, x, y);

	public getSize = (handle: number): WindowSize => this.native.getSize(handle);

	public setSize = (handle: number, width: number, height: number): void => this.native.setSize(handle, width, height);

	public getWindow = (handle?: number): WindowInfo | null => (this.native.getWindow(handle) as WindowInfo | null);

	public getAllWindows = (includeHidden?: boolean): WindowInfo[] => (this.native.getAllWindows(includeHidden) as WindowInfo[]);

	public getState = (handle: number): WindowState => (this.native.getState(handle) as WindowState);

	public maximize = (handle: number): void => this.native.maximize(handle);

	public minimize = (handle: number): void => this.native.minimize(handle);

	public restore = (handle: number): void => this.native.restore(handle);

	public close = (handle: number): void => this.native.close(handle);

	public focus = (handle: number): boolean => this.native.focus(handle);
}

export const windowBound = new WindowBound();