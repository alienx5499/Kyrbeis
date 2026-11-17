// K4.5: refuse to start without the throwaway database variable.
// Reads the environment only; it never starts a database client.
const value = process.env.TAMPER_DATABASE_URL;
if (value === undefined || value.trim() === "") {
  console.error(
    "TAMPER_DATABASE_URL is not set. Apply no attack; start the throwaway stack first.",
  );
  process.exit(1);
}
console.log("TAMPER_DATABASE_URL is set.");
