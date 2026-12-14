import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { start } from './lib/app.svelte';

mount(App, { target: document.body });
start();
