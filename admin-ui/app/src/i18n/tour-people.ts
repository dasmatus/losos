import { defineMessages } from "./define";

/* The first-run tour's steps for people (src/tour/steps.ts): the member's
 * own tour, for someone who uses the box without running it, and the steps
 * about people that both tours share. The rest is in tour.ts. */
export default defineMessages({
  "tour.menu.take": { en: "Take the tour", sk: "Spustiť prehliadku", de: "Tour starten" },

  "tour.welcome.title": { en: "Welcome to this box", sk: "Vitajte na tomto zariadení", de: "Willkommen auf dieser Box" },
  "tour.welcome.body": {
    en: "The apps here are yours to use. The sidebar takes you to each one, and Overview keeps them in one place.",
    sk: "Aplikácie tu môžete používať. Bočný panel vás dovedie ku každej z nich a Prehľad ich drží na jednom mieste.",
    de: "Die Apps hier kannst du nutzen. Die Seitenleiste bringt dich zu jeder, und die Übersicht hält sie an einem Ort.",
  },
  "tour.repos.title": { en: "Keep your code in Repos", sk: "Kód majte v Repos", de: "Halte deinen Code in Repos" },
  "tour.repos.body": {
    en: "Repos holds repositories, issues and boards on this box. Push with git as you always have, and a commit can close an issue.",
    sk: "Repos uchováva repozitáre, úlohy a tabule na tomto zariadení. Zmeny posielajte cez git ako vždy a commit môže uzavrieť úlohu.",
    de: "Repos hält Repositorys, Issues und Boards auf dieser Box. Push mit git wie gewohnt, und ein Commit kann ein Issue schließen.",
  },
  "tour.signIn.title": { en: "One sign-in for every app", sk: "Jedno prihlásenie pre všetky aplikácie", de: "Eine Anmeldung für alle Apps" },
  "tour.signIn.body": {
    en: "LosOS Login signs you in to every app on this box at once. Change your password or turn on two-step sign-in under Your account.",
    sk: "LosOS Login vás prihlási do všetkých aplikácií na tomto zariadení naraz. Heslo a dvojstupňové prihlásenie zmeníte v časti Váš účet.",
    de: "LosOS Login meldet dich bei allen Apps dieser Box auf einmal an. Passwort und Anmeldung in zwei Schritten änderst du unter Dein Konto.",
  },
  "tour.people.title": { en: "Bring your people", sk: "Pridajte svojich ľudí", de: "Hol deine Leute dazu" },
  "tour.people.body": {
    en: "Under Users, add the people who share this box. Each signs in at LosOS Login, sees the apps you open to them and gets a tour of their own.",
    sk: "V časti Používatelia pridajte ľudí, s ktorými zariadenie zdieľate. Každý sa prihlási cez LosOS Login, uvidí aplikácie, ktoré mu sprístupníte, a dostane vlastnú prehliadku.",
    de: "Unter Benutzer fügst du die Leute hinzu, die diese Box mit dir teilen. Alle melden sich bei LosOS Login an, sehen die Apps, die du ihnen freigibst, und bekommen eine eigene Tour.",
  },
  "tour.again.title": { en: "Find this tour again", sk: "Prehliadku nájdete znova", de: "Diese Tour wiederfinden" },
  "tour.again.body": {
    en: "Open the menu under your name at the foot of the sidebar and choose Take the tour.",
    sk: "Otvorte ponuku pod vaším menom dole v bočnom paneli a vyberte Spustiť prehliadku.",
    de: "Öffne das Menü unter deinem Namen unten in der Seitenleiste und wähle Tour starten.",
  },

  /* Words inside these steps' scenes that no other screen already has. */
  "tour.scene.member": { en: "Member", sk: "Člen", de: "Mitglied" },
  "tour.scene.login": { en: "LosOS Login", sk: "LosOS Login", de: "LosOS Login" },
  "tour.scene.signIn": { en: "Sign in", sk: "Prihlásiť sa", de: "Anmelden" },
  "tour.scene.todo": { en: "To do", sk: "Treba urobiť", de: "Zu erledigen" },
  "tour.scene.done": { en: "Done", sk: "Hotové", de: "Erledigt" },
  "tour.scene.commitHall": { en: "Hall booked, closes BAND-3", sk: "Sála zarezervovaná, uzatvára BAND-3", de: "Saal gebucht, schließt BAND-3" },
  "tour.scene.commitPosters": { en: "Add the poster", sk: "Pridaný plagát", de: "Plakat hinzugefügt" },
  "tour.scene.commitStart": { en: "First songs", sk: "Prvé piesne", de: "Erste Songs" },
});
