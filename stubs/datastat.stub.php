<?php

/**
 * IDE stubs for the datastat extension. Do not include this file at runtime.
 */

namespace DataStat;

class Exception extends \Exception {}

final class Dataset
{
    /**
     * Loads a CSV file. pandas: pandas.read_csv()
     *
     * @param array{
     *     delimiter?: string,
     *     decimal?: '.'|',',
     *     header?: bool,
     *     quoting?: bool,
     *     encoding?: 'utf-8'|'windows-1252',
     *     columns?: list<string|int>,
     *     maxRows?: int,
     *     maxGroups?: int,
     *     threads?: int
     * } $options
     * @throws Exception
     */
    public static function fromCsv(string $path, array $options = []): Dataset {}

    /** pandas: len(df) */
    public function rowCount(): int {}

    /**
     * Loaded column names. pandas: df.columns.tolist()
     *
     * @return list<string>
     */
    public function columns(): array {}

    /**
     * pandas: df[column].describe()
     *
     * @return array{count: int, missing: int, mean: ?float, std: ?float, min: ?float,
     *               q1: ?float, median: ?float, q3: ?float, max: ?float}
     * @throws Exception
     */
    public function describe(string $column): array {}

    /**
     * pandas: df.groupby(key)[value].agg(['count', 'sum', 'mean', 'min', 'max'])
     *
     * @return array<int|string, array{count: int, sum: float, mean: ?float, min: ?float, max: ?float}>
     * @throws Exception
     */
    public function groupBy(string $key, string $value): array {}

    /**
     * Pearson correlation. pandas: df[x].corr(df[y])
     *
     * @throws Exception
     */
    public function correlation(string $x, string $y): ?float {}

    /**
     * Least squares line. numpy: numpy.polyfit(x, y, 1)
     *
     * @return array{slope: ?float, intercept: ?float, r2: ?float}
     * @throws Exception
     */
    public function linearRegression(string $x, string $y): array {}

    /**
     * Pearson correlation between all columns, pairwise complete. pandas: df[columns].corr()
     *
     * @param list<string|int> $columns
     * @return array<int|string, array<int|string, ?float>>
     * @throws Exception
     */
    public function correlationMatrix(array $columns): array {}

    /** Questionnaire analysis over the data already loaded. */
    public function survey(): Survey {}

    /** Regression analysis over the data already loaded. */
    public function econometrics(): Econometrics {}
}

final class Econometrics
{
    /**
     * Least squares regression. R: fixest::feols()
     *
     * @param list<string|int> $terms column, log(column) or factor(column)
     * @param list<string|int> $fixedEffects column or a^b
     * @param array<string, string|int> $reference column => reference level
     * @return array{coefficients: array<int|string, array{estimate: float, se: ?float, t: ?float, p: ?float}>,
     *               n: int, r2: ?float, adjR2: ?float, withinR2: ?float, clusters: ?int,
     *               removed: array{missing: int, singletons: int}, collinear: list<string>}
     * @throws Exception
     */
    public function ols(string $response, array $terms, ?array $fixedEffects = null, ?string $cluster = null,
                        ?array $reference = null, bool $removeSingletons = true): array {}

    /**
     * The same regression for each value of a column. R: feols(split = ~column)
     *
     * @param list<string|int> $terms
     * @param list<string|int> $fixedEffects
     * @param array<string, string|int> $reference
     * @return array<int|string, array>
     * @throws Exception
     */
    public function olsSplit(string $split, string $response, array $terms, ?array $fixedEffects = null,
                             ?string $cluster = null, ?array $reference = null,
                             bool $removeSingletons = true): array {}
}

final class Survey
{
    /**
     * R: table(x)
     *
     * @return array<int|string, int>
     * @throws Exception
     */
    public function frequencies(string $column): array {}

    /**
     * Raw Cronbach's alpha. R: psych::alpha(x)$total$raw_alpha
     *
     * @param list<string|int> $columns
     * @throws Exception
     */
    public function cronbachAlpha(array $columns): ?float {}

    /**
     * R: psych::polychoric(x)$rho
     *
     * @param list<string|int> $columns
     * @return array<int|string, array<int|string, ?float>>
     * @throws Exception
     */
    public function polychoricMatrix(array $columns, bool $smooth = true): array {}
}
