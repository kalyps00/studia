#![allow(dead_code)]
#![cfg_attr(not(test), no_main)]
mod solution {
    
    pub fn range_extraction(a: &[i32]) -> String {
        /* 
        a.chunk_by(|&x, &y| y == x + 1)
        .map(|chunk| match chunk {
            [first, second] => format!("{first},{second}"),
            [first, .., last] => format!("{first}-{last}"),
            [single] => format!("{single}"),
            [] => String::new(),
        })
        .collect::<Vec<_>>()
        .join(",")
        */
        a.iter()
            .fold(Vec::<(i32, i32)>::new(), |mut acc, &x| {
                match acc.last_mut(){
                    Some((_, end)) if *end + 1 == x => *end = x,
                    _ => acc.push((x, x)),
                }
                acc
            })
            .into_iter()
            .map(|(start, end)| match end - start {
                    0 => format!("{start}"),
                    1 => format!("{start},{end}"),
                    _ => format!("{start}-{end}"),
                })
            .collect::<Vec::<String>>()
            .join(",")
                
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(solution::range_extraction(&[-6,-3,-2,-1,0,1,3,4,5,7,8,9,10,11,14,15,17,18,19,20]), "-6,-3-1,3-5,7-11,14,15,17-20");	
        assert_eq!(solution::range_extraction(&[-3,-2,-1,2,10,15,16,18,19,20]), "-3--1,2,10,15,16,18-20");
    }
    #[test]
    fn my_test1() {
        assert_eq!(solution::range_extraction(&[1,2,3,4]), "1-4");
    }
    #[test]
    fn my_test2() {
        assert_eq!(solution::range_extraction(&[1,3,5,7]), "1,3,5,7");
    }
    #[test]
    fn my_test3() {
        assert_eq!(solution::range_extraction(&[1,2,3,5,6,7,9]), "1-3,5-7,9");
    }
    #[test]
    fn my_test4(){
        assert_eq!(solution::range_extraction(&[-10,-9,-8,-7]), "-10--7");
    }
}
