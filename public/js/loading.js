const STORAGE_KEY = "mats-os-loading-game";

function createInitialState() {
    return {
        progress: 0,
        angle: 45,
        waiting_for_puzzle: false,
        question: "",
        answers: [],
        correct_answer: 0,
        completed: false
    };
}

function isValidState(state) {
    return state !== null &&
        typeof state === "object" &&
        Number.isInteger(state.progress) &&
        state.progress >= 0 &&
        state.progress <= 100 &&
        Number.isInteger(state.angle) &&
        state.angle >= -180 &&
        state.angle <= 180 &&
        typeof state.waiting_for_puzzle === "boolean" &&
        typeof state.question === "string" &&
        Array.isArray(state.answers) &&
        Number.isInteger(state.correct_answer) &&
        typeof state.completed === "boolean";
}

let storageAvailable = true;

function loadState() {
    try {
        const savedState = localStorage.getItem(STORAGE_KEY);
        if (savedState === null) {
            return createInitialState();
        }

        const state = JSON.parse(savedState);
        if (isValidState(state)) {
            return state;
        }

        console.error("Saved loading-game state is invalid; resetting it.");
        localStorage.removeItem(STORAGE_KEY);
    } catch (error) {
        storageAvailable = false;
        console.error("Could not load saved loading-game state:", error);
    }

    return createInitialState();
}

let gameState = loadState();

function saveAndUpdate() {
    try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(gameState));
    } catch (error) {
        storageAvailable = false;
        console.error("Could not save loading-game state:", error);
    }

    updateUI(gameState);
}

function createQuestion() {
    const puzzleNumber = Math.floor(gameState.progress / 15) % 4;
    const questions = [
        {
            question: "Hva forbedrer lagringsytelsen?",
            answers: ["SSD", "Delete System32", "Slå av skjermen"]
        },
        {
            question: "Serveren svarer ikke.",
            answers: ["Restart tjenesten", "Hell vann på PC-en", "Kast ruteren"]
        },
        {
            question: "Maskinen mangler RAM.",
            answers: ["Installer RAM", "Åpne flere faner", "Slå på Caps Lock"]
        },
        {
            question: "Disken er full.",
            answers: ["Rydd temporære filer", "Installer Windows igjen", "Ta skjermbilde"]
        }
    ];

    const puzzle = questions[puzzleNumber];
    gameState.question = puzzle.question;
    gameState.answers = puzzle.answers;
    gameState.correct_answer = 0;
}

function rotate(amount) {
    if (gameState.completed) {
        return;
    }

    gameState.angle += amount;
    if (gameState.angle > 180) {
        gameState.angle = -180;
    } else if (gameState.angle < -180) {
        gameState.angle = 180;
    }

    if (Math.abs(gameState.angle) <= 5 && !gameState.waiting_for_puzzle) {
        gameState.waiting_for_puzzle = true;
        createQuestion();
    }

    saveAndUpdate();
}

function answer(answerIndex) {
    if (!gameState.waiting_for_puzzle) {
        return;
    }

    if (answerIndex === gameState.correct_answer) {
        gameState.progress = Math.min(100, gameState.progress + 15);
    } else {
        gameState.progress = Math.max(0, gameState.progress - 10);
    }

    gameState.waiting_for_puzzle = false;
    gameState.question = "";
    gameState.answers = [];
    gameState.completed = gameState.progress >= 100;
    saveAndUpdate();
}

function resetGame() {
    gameState = createInitialState();
    saveAndUpdate();
}

async function loadHighscores() {
    const leaderboard = document.getElementById("highscore-list");
    const status = document.getElementById("leaderboard-status");
    leaderboard.replaceChildren();

    try {
        const response = await fetch("/api/loading/highscores");
        const scores = await response.json();
        if (!response.ok) {
            throw new Error(scores.error || "Could not load high scores.");
        }

        if (scores.length === 0) {
            status.textContent = "No high scores yet.";
            return;
        }

        status.textContent = "";
        for (const highscore of scores) {
            const entry = document.createElement("li");
            entry.textContent = `${highscore.username}: ${highscore.score}%`;
            leaderboard.appendChild(entry);
        }
    } catch (error) {
        console.error("Could not load high scores:", error);
        status.textContent = "Could not load high scores. Please try again later.";
    }
}

async function submitHighscore(event) {
    event.preventDefault();
    const usernameInput = document.getElementById("highscore-username");
    const message = document.getElementById("highscore-message");
    const username = usernameInput.value.trim();

    if (!/^[A-Za-z][A-Za-z0-9_]{2,19}$/.test(username)) {
        message.textContent =
            "Username must be 3-20 characters, start with a letter, and contain only letters, numbers, or underscores.";
        return;
    }

    try {
        const response = await fetch("/api/loading/highscores", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ username, score: gameState.progress })
        });
        const result = await response.json();
        if (!response.ok) {
            throw new Error(result.error || "Could not save your score.");
        }

        message.textContent = result.updated
            ? `Saved ${result.highscore.score}% for ${result.highscore.username}.`
            : `${result.highscore.username}'s best score is already ${result.highscore.score}%.`;
        await loadHighscores();
    } catch (error) {
        console.error("Could not save high score:", error);
        message.textContent = error.message || "Could not save your score.";
    }
}

function updateUI(data) {
    const progressBar = document.getElementById("progress-bar");
    const progressOuter = document.querySelector(".loading-bar-outer");
    const progressText = document.getElementById("progress-text");
    const statusText = document.getElementById("status-text");
    const question = document.getElementById("puzzle-question");
    const choiceA = document.getElementById("choice-a");
    const choiceB = document.getElementById("choice-b");
    const choiceC = document.getElementById("choice-c");
    const choicePuzzle = document.getElementById("choice-puzzle");
    const winScreen = document.getElementById("win-screen");

    progressBar.style.width = data.progress + "%";
    progressText.textContent = data.progress + "%";

    if (progressOuter) {
        progressOuter.style.transform = `rotate(${data.angle}deg)`;
    }

    if (data.completed) {
        winScreen.style.display = "block";
        choicePuzzle.classList.add("hidden");
        statusText.textContent = "System fully loaded.";
    } else {
        winScreen.style.display = "none";

        if (data.waiting_for_puzzle && data.answers.length >= 3) {
            choicePuzzle.classList.remove("hidden");
            question.textContent = data.question;
            choiceA.textContent = data.answers[0];
            choiceB.textContent = data.answers[1];
            choiceC.textContent = data.answers[2];
        } else {
            choicePuzzle.classList.add("hidden");
        }

        statusText.textContent = data.waiting_for_puzzle
            ? "Justering påkrevd!"
            : "Progress: " + data.progress + "%";
    }

    if (!storageAvailable) {
        statusText.textContent += " Progress could not be saved in this browser.";
    }
}

window.addEventListener("DOMContentLoaded", () => {
    document.getElementById("rotate-left").addEventListener("click", () => rotate(-15));
    document.getElementById("rotate-right").addEventListener("click", () => rotate(15));
    document.getElementById("choice-a").addEventListener("click", () => answer(0));
    document.getElementById("choice-b").addEventListener("click", () => answer(1));
    document.getElementById("choice-c").addEventListener("click", () => answer(2));
    document.getElementById("restart-btn").addEventListener("click", resetGame);
    document.getElementById("highscore-form").addEventListener("submit", submitHighscore);
    updateUI(gameState);
    loadHighscores();
});
