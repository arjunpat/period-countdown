import { vi } from 'vitest';

// The modules read where the page runs as they load: a development build's.
vi.stubGlobal('location', new URL('http://localhost:8082/settings'));
