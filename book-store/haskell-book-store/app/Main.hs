import Data.List (minimumBy)

data Book = First | Second | Third | Fourth | Fifth deriving (Eq, Ord, Show)

input :: [Book]
-- 5120
-- input = [First, First, Second, Third, Fourth, Fourth, Fifth, Fifth]

-- 10000
input = [First, Second, Second, Third, Third, Third, Fourth, Fourth, Fourth, Fourth, Fifth, Fifth, Fifth, Fifth, Fifth]

-- 14560
-- input = [First, First, First, First, First, First, Second, Second, Second, Second, Second, Second, Third, Third, Third, Third, Third, Third, Fourth, Fourth, Fifth, Fifth]

main :: IO ()
-- main = print $ allMin [1, 1, 2, 3, 4, 5, 6]

-- main = print $ total [First, First, Second, Third, Fourth, Fourth, Fifth, Fifth]

-- main = print $ findMinBaskets [First, First, Second, Third, Fourth, Fourth, Fifth, Fifth] [[]]

-- main = print $ findMinBaskets [First, Second, Second, Third, Third, Third, Fourth, Fourth, Fourth, Fourth, Fifth, Fifth, Fifth, Fifth, Fifth] [[]]

-- main = print $ findMinBaskets [First, First, Second, Second, Third, Third, Fourth, Fifth, First, First, Second, Second, Third, Third, Fourth, Fifth] [[]]

main = do
  print $ total input
  print $ findMinBaskets input [[]]

-- main = print $ total [First, First, First, First, First, First, Second, Second, Second, Second, Second, Second, Third, Third, Third, Third, Third, Third, Fourth, Fourth, Fifth, Fifth]

total :: [Book] -> Int
total books = basketsCost $ findMinBaskets books initialBaskets
  where
    initialBaskets = [[], [], []] -- Three lists here to expand space of possibilities, heuristic to help reach better solutions
    -- initialBaskets = [[]] --

basketsCost :: [[Book]] -> Int
basketsCost baskets = sum [round (((dlength books * 8.0) * discount books) * 100) :: Int | books <- baskets]

findMinBaskets :: [Book] -> [[Book]] -> [[Book]]
findMinBaskets [] baskets = baskets
findMinBaskets (book : books) baskets
  | length pBaskets > 0 = minimumBy minimumByFn pBaskets
  | otherwise = findMinBaskets (book : books) (baskets ++ [[]])
  where
    minimumByFn a b = compare (basketsCost a) (basketsCost b)
    pBaskets =
      take
        3 -- silly but eficcient optimization, makes big instances get the min cost
        [ findMinBaskets books (take i baskets ++ [basket ++ [book]] ++ drop (i + 1) baskets)
        | (i, basket) <- zip [0 ..] baskets,
          not $ elem book basket
        ]

discount :: [Book] -> Double
discount books
  | null books = 0.0
  | length books == 1 = 1.0
  | length books == 2 = 0.95
  | length books == 3 = 0.9
  | length books == 4 = 0.8
  | length books == 5 = 0.75
  | otherwise = 1.0

dlength :: [Book] -> Double
dlength l = fromIntegral (length l) :: Double
