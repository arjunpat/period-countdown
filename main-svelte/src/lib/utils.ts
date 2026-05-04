export function clone<T>(obj: T): T {
	return JSON.parse(JSON.stringify(obj));
}

export function greeting() {
	const greetings = ['Welcome', '欢迎', 'स्वागत हे', 'Bienvenido', 'خوش آمدی', 'Bienvenue', 'желанный', 'Bem vinda', 'Benvenuto', 'Gratus mihi venis', 'Welkom', 'ברוך הבא', 'ようこそ'];
	const greeting = greetings[Math.floor(Math.random() * greetings.length)];
	console.log(`%c${greeting}`, 'background: #fccb0b; color: #000; font-size: 34px; padding: 6px 20px; font-family: \'sans-serif\'; border-radius: 4px;');
	console.log('https://github.com/arjunpat/period-countdown');
}

export const isExtn = window.location.pathname === '/extn';

export function openLink(url: string) {
	if (isExtn) {
		window.open(url, '_blank');
	} else {
		window.location.href = url;
	}
}
