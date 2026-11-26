import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import App from "./App";

it("shows the app name as the main heading", () => {
  render(<App />);

  expect(
    screen.getByRole("heading", { name: "contaman", level: 1 }),
  ).toBeTruthy();
});
