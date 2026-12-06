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
export declare class WindowBound {
    private native;
    getPosition: (handle: number) => WindowPosition;
    setPosition: (handle: number, x: number, y: number) => void;
    getSize: (handle: number) => WindowSize;
    setSize: (handle: number, width: number, height: number) => void;
    getWindow: (handle?: number) => WindowInfo | null;
    getAllWindows: (includeHidden?: boolean) => WindowInfo[];
    getState: (handle: number) => WindowState;
    maximize: (handle: number) => void;
    minimize: (handle: number) => void;
    restore: (handle: number) => void;
    close: (handle: number) => void;
    focus: (handle: number) => boolean;
}
export declare const windowBound: WindowBound;
