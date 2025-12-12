import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export default function App() {
  const [result, setResult] = useState<any>(null);
  const [loading, setLoading] = useState<boolean>(false);

  async function solve() {
    setLoading(true);
    try {
      const r = await invoke("solve_simplex");
      console.log("RESULT:", r);
      setResult(r);
    } catch (err) {
      console.error("Ошибка solve_simplex:", err);
      setResult({ error: String(err) });
    } finally {
      setLoading(false);
    }
  }

  // функция для преобразования SimplexTable в массив массивов
  function tableToMatrix(table: any) {
    const matrix: number[][] = [];
    // строки a + b
    for (let i = 0; i < table.a.length; i++) {
      matrix.push([...table.a[i], table.b[i]]);
    }
    // строка c + z
    matrix.push([...table.c, 0]);
    return matrix;
  }

  return (
    <main className="max-w-4xl mx-auto mt-10 p-6 bg-white shadow-xl rounded-xl border border-gray-200">
      <h1 className="text-3xl font-bold mb-6 text-gray-800">Simplex Solver</h1>

      <button
        onClick={solve}
        disabled={loading}
        className="
          px-6 py-3 rounded-lg text-white font-semibold
          transition
          bg-blue-600 hover:bg-blue-700
          disabled:bg-gray-400 disabled:cursor-not-allowed
        "
      >
        {loading ? "Обработка..." : "Решить задачу"}
      </button>

      {result?.error && (
        <div className="mt-8 p-4 bg-red-100 border border-red-300 text-red-700 rounded-lg">
          Ошибка: {result.error}
        </div>
      )}

      {result && !result.error && (
        <div className="mt-10 space-y-8">
          <section>
            <h2 className="text-2xl font-semibold mb-4">Итог</h2>
            <div className="grid grid-cols-3 gap-4 text-lg">
              <div className="bg-gray-50 p-4 rounded-lg border">
                <span className="font-semibold text-gray-700">x1:</span>{" "}
                {result?.x?.[0]}
              </div>
              <div className="bg-gray-50 p-4 rounded-lg border">
                <span className="font-semibold text-gray-700">x2:</span>{" "}
                {result?.x?.[1]}
              </div>
              <div className="bg-gray-50 p-4 rounded-lg border">
                <span className="font-semibold text-gray-700">Z:</span>{" "}
                {result?.z}
              </div>
            </div>
          </section>

          <section>
            <h2 className="text-2xl font-semibold mb-4">Симплекс-таблицы</h2>
            <div className="space-y-6">
              {Array.isArray(result.tables) &&
                result.tables.map((t: any, i: number) => {
                  const matrix = tableToMatrix(t);

                  return (
                    <div
                      key={i}
                      className="
                        bg-gray-50 p-5 border rounded-xl shadow-sm
                        hover:shadow-md transition
                      "
                    >
                      <h3 className="font-semibold text-xl mb-3 text-gray-800">
                        Таблица {i + 1}
                      </h3>

                      <div className="overflow-x-auto">
                        <table className="w-full border-collapse text-sm">
                          <tbody>
                            {matrix.map((row, rowIndex) => (
                              <tr key={rowIndex}>
                                {row.map((cell, colIndex) => {
                                  const isLastCol = colIndex === row.length - 1;
                                  return (
                                    <td
                                      key={colIndex}
                                      className={`
                                        border px-3 py-2 text-center
                                        ${
                                          isLastCol
                                            ? "font-semibold bg-gray-100"
                                            : "bg-white"
                                        }
                                      `}
                                    >
                                      {cell.toFixed(2)}
                                    </td>
                                  );
                                })}
                              </tr>
                            ))}
                          </tbody>
                        </table>
                      </div>
                    </div>
                  );
                })}
            </div>
          </section>
        </div>
      )}
    </main>
  );
}
