
/*  RESULT */

class Result {
    result;
    constructor(result) {
        this.result = result;
    }
    get d() {
        return this.result;
    }
    static ok(value) {
        return new Result({
            ok: true,
            value: value,
        });
    }
    static err(error) {
        return new Result({
            ok: false,
            error: error,
        });
    }
    andThen(fn) {
        if (this.result.ok) return new Result({
            ok: true,
            value: fn(this.result.value),
        });
        return new Result(this.result);
    }
    mapErr(fn) {
        if (this.result.ok) return new Result(this.result);
        return new Result({
            ok: false,
            error: fn(this.result.error),
        });
    }
}

const Ok = value => Result.ok(value);
const Err = error => Result.err(error);

class Option {
    option;
    constructor(option) {
        this.option = option;
    }
    get d() {
        return this.option;
    }
    static some(value) {
        return new Option({
            some: true,
            value: value
        });
    }
    static none() {
        return new Option({
            some: false
        });
    }
    andThen(fn) {
        if (this.option.some) return new Option({
            some: true,
            value: fn(this.option.value)
        });
        return new Option(this.option);
    }
}

const Some = value => Option.some(value);
const None = () => Option.none();

/*  THEME */

var DefaultTheme;

(function(DefaultTheme) {
    DefaultTheme["Light"] = "light";
    DefaultTheme["Dark"] = "dark";
})(DefaultTheme || (DefaultTheme = {}));

class Theme {
    static current;
    static values=[];
    static modeButtons=[];
    constructor() {}
    static new(themes) {
        Theme.values = Object.values(themes);
    }
    static default() {
        Theme.new(DefaultTheme);
    }
    static isTheme(value) {
        return (typeof value === "string" || typeof value === "number") && Theme.values.includes(value);
    }
    static getFromLS() {
        const value = window.localStorage.getItem("theme");
        if (value !== null && Theme.isTheme(value)) return Ok(value);
        return Err("No theme was set");
    }
    static getFromHtml() {
        const value = document.documentElement.dataset.theme;
        if (value !== void 0 && Theme.isTheme(value)) return Ok(value);
        return Err("No theme was set");
    }
    static getTheme() {
        return Theme.current;
    }
    static setTheme(theme) {
        if (!Theme.isTheme(theme)) throw new Error("Invalid theme");
        const storedTheme = String(theme);
        const next = String(Theme.nextTheme(theme));
        const label = next[0].toUpperCase() + next.slice(1);
        Theme.current = storedTheme;
        window.localStorage.setItem("theme", storedTheme);
        document.documentElement.dataset.theme = storedTheme;
        Theme.modeButtons.forEach(button => {
            button.textContent = `Change to ${label} Mode`;
        });
    }
    static nextTheme(theme) {
        const index = Theme.values.indexOf(theme);
        if (index < 0 || Theme.values.length === 0) throw new Error("Invalid theme or no themes configured");
        return Theme.values[(index + 1) % Theme.values.length];
    }
    static newModeButton() {
        const modeChangeE = document.createElement("a");
        modeChangeE.style.cursor = "pointer";
        modeChangeE.style.textDecoration = "underline";
        modeChangeE.addEventListener("click", () => {
            const currentTheme = Theme.getFromHtml();
            currentTheme.d.ok && Theme.setTheme(Theme.nextTheme(currentTheme.d.value));
        });
        return modeChangeE;
    }
}

Theme.default();
const savedTheme = Theme.getFromLS();
savedTheme.d.ok && Theme.setTheme(savedTheme.d.value);
