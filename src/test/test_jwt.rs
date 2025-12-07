use crate::http_server::jwt::JWT;

#[test]
fn jwt_generate() {
    let secret = "0EV4OpDKXJCi+xTY7ux4Mi2HyWPun2BJ30300cauKUA=";
    let jwt_obj = JWT::create("NewYork".to_string(), secret.to_string());
    let jwt = jwt_obj.to_string().unwrap();
    println!("JWT: {}", jwt);
    let name = JWT::verify(jwt, secret.to_string()).unwrap();
    println!("Name: {}", name);
    assert_eq!(name.as_str(), "NewYork");
}
