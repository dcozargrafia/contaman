import { describe, expect, it } from "vitest";
import { formatCents, parseEuros } from "./money";

const NBSP = "\u00a0";

describe("formatCents", () => {
  it.each([
    [0, `0,00${NBSP}€`],
    [5, `0,05${NBSP}€`],
    [8740, `87,40${NBSP}€`],
    [100000, `1.000,00${NBSP}€`],
    [123456, `1.234,56${NBSP}€`],
    [123456789, `1.234.567,89${NBSP}€`],
    [-6432, `−64,32${NBSP}€`],
    [-123456, `−1.234,56${NBSP}€`],
  ])("formats %i cents as %s", (cents, expected) => {
    expect(formatCents(cents)).toBe(expected);
  });
});

describe("parseEuros", () => {
  it.each([
    ["0", 0],
    ["0,00", 0],
    ["-0", 0],
    ["5", 500],
    ["5,5", 550],
    ["5,05", 505],
    ["87,40", 8740],
    ["1.234,56", 123456],
    ["1.234.567,89", 123456789],
    ["1234,56", 123456],
    ["1234.56", 123456],
    ["12.5", 1250],
    ["1.234", 123400],
    ["-64,32", -6432],
    ["−64,32", -6432],
    ["-3,60", -360],
    ["  87,40  ", 8740],
    ["0,1", 10],
    ["90071992547409,91", 9007199254740991],
  ])("reads %j as %i cents", (input, expected) => {
    expect(parseEuros(input)).toBe(expected);
  });

  it.each([
    "",
    "   ",
    "abc",
    "1,234",
    "1,2345",
    "1.2345",
    "1.23,456",
    "12.34.56",
    "1..234,00",
    ",50",
    "5,",
    "5,5,5",
    "--5",
    "+5",
    "1e3",
    "5 €",
    "1 234,56",
    "0,001",
    "90071992547410,00",
  ])("rejects %j", (input) => {
    expect(parseEuros(input)).toBeUndefined();
  });
});
