import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';
import type { Component, ComponentType, SvelteComponent } from 'svelte';
import type { IconProps } from 'lucide-svelte';

export function cn(...inputs: ClassValue[]): string {
	return twMerge(clsx(inputs));
}

export type IconComponent =
	| Component<{ class?: string }>
	| ComponentType<SvelteComponent<IconProps>>;

export type WithElementRef<T, U extends HTMLElement = HTMLElement> = T & {
	ref?: U | null;
};

export type WithoutChild<T> = T extends { child?: unknown } ? Omit<T, 'child'> : T;
export type WithoutChildren<T> = T extends { children?: unknown } ? Omit<T, 'children'> : T;
export type WithoutChildrenOrChild<T> = WithoutChildren<WithoutChild<T>>;
