import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { glideMs, Progress } from './progress.svelte';

beforeEach(() => {
	vi.useFakeTimers();
});

afterEach(() => {
	vi.useRealTimers();
});

function state(progress: Progress) {
	return { value: progress.value, gliding: progress.gliding };
}

test('fills smoothly through the first percent', () => {
	const progress = new Progress();
	progress.update(0.25);
	expect(state(progress)).toEqual({ value: 0.0025, gliding: false });
	progress.update(0.5);
	expect(state(progress)).toEqual({ value: 0.005, gliding: false });
});

test('glides to each whole percent', () => {
	const progress = new Progress();
	progress.update(37.4);
	expect(state(progress)).toEqual({ value: 0.37, gliding: true });

	progress.update(38.2);
	expect(progress.value).toBe(0.37);

	vi.advanceTimersByTime(glideMs);
	expect(progress.gliding).toBe(false);
	progress.update(38.2);
	expect(state(progress)).toEqual({ value: 0.38, gliding: true });
});

test('rests within a percent', () => {
	const progress = new Progress();
	progress.update(37.4);
	vi.advanceTimersByTime(glideMs);
	progress.update(37.9);
	expect(state(progress)).toEqual({ value: 0.37, gliding: false });
});

test('fills smoothly through the last percent', () => {
	const progress = new Progress();
	progress.update(99.2);
	expect(state(progress)).toEqual({ value: 0.99, gliding: true });
	vi.advanceTimersByTime(glideMs);
	progress.update(99.5);
	expect(state(progress)).toEqual({ value: 0.995, gliding: false });
});

test('glides back when the next event starts', () => {
	const progress = new Progress();
	progress.update(99.2);
	vi.advanceTimersByTime(glideMs);
	progress.update(0.1);
	expect(state(progress)).toEqual({ value: 0, gliding: true });
	vi.advanceTimersByTime(glideMs);
	progress.update(0.3);
	expect(state(progress)).toEqual({ value: 0.003, gliding: false });
});
