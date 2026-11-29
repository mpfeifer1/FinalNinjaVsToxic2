class com.nitrome.toxic.ShooterRobot extends MovieClip
{
   var anim;
   var bullet_left;
   var bullet_right;
   var game;
   var debris = new Array({id:98,x:-14,y:-10},{id:99,x:14,y:-11});
   function ShooterRobot()
   {
      super();
   }
   function init(game)
   {
      this.game = game;
   }
   function doPause()
   {
      this.anim.stop();
   }
   function doUnpause()
   {
      this.anim.play();
   }
   function doFire()
   {
      this.game.fireShooterBullet(this._x + this.bullet_left._x,this._y + this.bullet_left._y,0);
      this.game.fireShooterBullet(this._x + this.bullet_right._x,this._y + this.bullet_right._y,1);
   }
   function doExplode()
   {
      this.game.createExplosion(this._x,this._y,this._name,100);
      this.game.createDebris(this._x,this._y,this.debris);
      this.removeMovieClip();
   }
}
