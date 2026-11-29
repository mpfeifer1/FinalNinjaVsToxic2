package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1250")]
   public dynamic class BulletHitMC extends MovieClip
   {
      
      public function BulletHitMC()
      {
         super();
         addFrameScript(7,this.frame8);
      }
      
      internal function frame8() : *
      {
         parent.removeChild(this);
         stop();
      }
   }
}

