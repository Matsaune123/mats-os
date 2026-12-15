const LONN_PER_HOUR = 850
const HOUR_LIMIT = 10

let hourCountInput = document.getElementById("hour-count-input");
let calculateButton = document.getElementById("calculate-button");
let orderTotal = document.getElementById("order-total");

calculateButton.addEventListener("click", function () {
  let hourCount = Number(hourCountInput.value);
  let totalPrice = hourCount * LONN_PER_HOUR;

    if (hourCount > 0) {
        orderTotal.style.color = "var(--primary-color)";
            
        if (hourCount >= HOUR_LIMIT) {

            orderTotal.textContent = hourCount + " timer: " + totalPrice + " kr"+" og over 10 timer så da trenger det godkjenning";
            orderTotal.style.color = "var(--error)";
        }
          
        else {
            orderTotal.textContent = hourCount + " timer: " + totalPrice + " kr";
        }
    }
        
    else {
        orderTotal.textContent = "Vennligst skriv inn et gyldig antall timer.";
        orderTotal.style.color = "var(--error)";  
    };
});
