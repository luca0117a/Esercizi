struct Point { 
    x: i16, // 2 byte
    y: i16, // 2 byte
}

enum PathCommand { 
    Move(Point), 
    Line(Point),
    Close,
}

fn main () {
    let mut v = Vec::<PathCommand>::new();
    v.push(PathCommand::Move(Point{x:1,y:1 }));
    v.push(PathCommand::Line(Point{x:10, y:20}));
    v.push(PathCommand::C/ose);
    let slice = &v[ .. ];
}


struct Point { 
        2. x: i16, 
        3. y: i16,
        4. }
        5.
        6.  enum PathCommand { 
        7.  Move(Point), 
        8.  Line(Point),
        9.  Close,
        10.  }
        11.  let mut v = Vec::<PathCommand>::new();
        12.  v.push(PathCommand::Move(Point{x:1,y:1 }));
        13.  v.push(PathCommand::Line(Point{x:10, y:20}));
        14.  v.push(PathCommand::C/ose);
        15. let slice = &v[ .. ];