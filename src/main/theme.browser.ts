/// <reference types="@types/web" />

// Script for changing theme modes
(function () {
	const scriptE = document.currentScript;
	if (!scriptE) {
		console.log("Couldn't find current script element.");
		return;
	}
	const htmlE = document.documentElement;
	if (!htmlE) {
		console.log("Couldn't find document element.");
		return;
	}
	const modeChangeE = document.createElement("a");
	// Function to set theme
	function setTheme(theme: string) {
		if (theme === "light") {
			window.localStorage.setItem("theme", "light");
			htmlE.dataset.theme = "light";
			modeChangeE.textContent = "Change to Dark Mode";
		} else {
			window.localStorage.setItem("theme", "dark");
			htmlE.dataset.theme = "dark";
			modeChangeE.textContent = "Change to Light Mode";
		}
	}
	// Set to localstorage type
	{
		const theme = window.localStorage.getItem("theme");
		if (theme) setTheme(theme);
	}
	// Change mode element
	modeChangeE.style.cursor = "pointer";
	modeChangeE.style.textDecoration = "underline";
	modeChangeE.addEventListener("click", () => {
		if (htmlE.dataset.theme === "light") {
			setTheme("dark");
		} else {
			setTheme("light");
		}
	});
	scriptE.parentNode?.insertBefore(modeChangeE, scriptE.nextSibling);
})();
