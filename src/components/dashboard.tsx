"use client";

import React, { useState } from "react";
import { motion, AnimatePresence } from "framer-motion";
import {
    Volume2,
    Power,
    X
} from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

export default function Dashboard() {
    const [isActive, setIsActive] = useState(true);
    const [volume, setVolume] = useState(0.5);

    const handleVolumeChange = async (val: number) => {
        setVolume(val);
        try {
            await invoke("set_volume", { volume: val });
        } catch (e) {
            console.error("Failed to set volume", e);
        }
    };

    const toggleEngine = async () => {
        const newState = !isActive;
        setIsActive(newState);
        try {
            await invoke("set_enabled", { enabled: newState });
        } catch (e) {
            console.error("Failed to toggle engine", e);
        }
    };

    const closeWindow = async () => {
        try {
            const win = getCurrentWindow();
            await win.hide();
        } catch (e) {
            console.error("Failed to hide window", e);
        }
    };

    return (
        <div className="flex items-center justify-center select-none bg-transparent min-h-screen font-sans">
            {/* Draggable Card Area */}
            <div
                data-tauri-drag-region
                className="relative w-full max-w-[280px] bg-[#0A0A0A]/95 rounded-[48px] p-8 space-y-10 backdrop-blur-3xl cursor-default group outline-none ring-0 border-none shadow-none"
            >
                {/* Minimal Close Button */}
                <button
                    onClick={closeWindow}
                    className="absolute top-8 right-8 p-2 rounded-full text-neutral-600 hover:text-white hover:bg-white/5 transition-all opacity-0 group-hover:opacity-100 z-50 focus:outline-none outline-none border-none"
                >
                    <X size={14} />
                </button>

                {/* Master Toggle */}
                <div className="flex flex-col items-center gap-6 pt-2">
                    <button
                        onClick={toggleEngine}
                        className={`group relative flex items-center justify-center w-24 h-24 rounded-full transition-all duration-500 focus:outline-none outline-none border-none ${isActive ? 'bg-white text-black shadow-[0_0_30px_rgba(255,255,255,0.2)]' : 'bg-neutral-800 text-neutral-500'
                            }`}
                    >
                        <Power size={36} />
                        <AnimatePresence>
                            {isActive && (
                                <motion.div
                                    initial={{ opacity: 0, scale: 0.8 }}
                                    animate={{ opacity: 1, scale: 1.3 }}
                                    exit={{ opacity: 0, scale: 0.8 }}
                                    className="absolute inset-0 rounded-full bg-white/10 blur-2xl -z-10 pointer-events-none"
                                />
                            )}
                        </AnimatePresence>
                    </button>

                    <div className="space-y-1 text-center pointer-events-none">
                        <p className="text-[10px] font-black uppercase tracking-[0.2em] text-neutral-500">
                            Keyboard Sound
                        </p>
                        <p className={`text-xs font-black uppercase tracking-[0.1em] transition-colors duration-500 ${isActive ? 'text-white' : 'text-neutral-700'}`}>
                            {isActive ? "ON" : "OFF"}
                        </p>
                    </div>
                </div>

                {/* Volume Control */}
                <div className="space-y-6 pb-2">
                    <div className="flex justify-between items-center text-[10px] font-black uppercase tracking-widest text-neutral-500 px-2 pointer-events-none">
                        <div className="flex items-center gap-2">
                            <Volume2 size={12} />
                            <span>Volume</span>
                        </div>
                        <span className="font-mono">{Math.round(volume * 100)}%</span>
                    </div>
                    <div className="px-1">
                        <input
                            type="range"
                            min="0"
                            max="1"
                            step="0.01"
                            value={volume}
                            onChange={(e) => handleVolumeChange(parseFloat(e.target.value))}
                            className="w-full h-1 bg-neutral-800 rounded-full appearance-none cursor-pointer accent-white hover:accent-neutral-200 transition-all focus:outline-none outline-none"
                        />
                    </div>
                </div>

                {/* Brand Footer */}
                <div className="text-center opacity-30 pointer-events-none">
                    <p className="text-[7px] font-black text-neutral-600 tracking-[0.5em] uppercase">
                        REDUCED EDITION
                    </p>
                </div>
            </div>
        </div>
    );
}
