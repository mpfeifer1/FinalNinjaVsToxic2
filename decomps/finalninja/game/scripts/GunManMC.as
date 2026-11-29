package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1632")]
   public dynamic class GunManMC extends MovieClip
   {
      
      public var man:MovieClip;
      
      public function GunManMC()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

