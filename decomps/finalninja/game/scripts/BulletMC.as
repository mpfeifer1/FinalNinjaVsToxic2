package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol318")]
   public dynamic class BulletMC extends MovieClip
   {
      
      public function BulletMC()
      {
         super();
         addFrameScript(14,this.frame15);
      }
      
      internal function frame15() : *
      {
         gotoAndPlay(1);
      }
   }
}

